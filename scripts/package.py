import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile

if sys.version_info < (3, 11):
    sys.exit("Packaging requires Python 3.11 or newer. Set PYTHON to its executable.")
import tomllib


DEVICE = "aarch64-unknown-linux-gnu"
MAC = "aarch64-apple-darwin"
WEB = "wasm32-unknown-emscripten"
GAME = "windbell-isle"
DIST = Path(os.environ.get("GIZLET_DIST_DIR", "dist"))


def cargo_paths(target):
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version=1", "--filter-platform", target,
    ]))
    crates = {item["name"]: Path(item["manifest_path"]).parent for item in metadata["packages"]}
    return Path(metadata["target_directory"]) / target / "release", crates


def device_env():
    runtime = Path(os.environ.get("GIZLET_RAYLIB_LIB", "")).resolve()
    library = runtime / "libraylib.so"
    if not library.is_file():
        sys.exit("Set GIZLET_RAYLIB_LIB to the directory containing Runtime 1 libraylib.so")
    data = library.read_bytes()
    if (not data.startswith(b"\x7fELF\x02\x01") or data[16:20] != b"\x03\x00\xb7\x00"
            or b"libraylib.so.600\x00" not in data):
        sys.exit(f"{library} must be the AArch64 Runtime 1 shared library for raylib 6.0")
    if not shutil.which("zig"):
        sys.exit("Install Zig to build the Gizlet OS package")
    zig = subprocess.check_output(["zig", "env"], text=True)
    match = re.search(r'(?:\.lib_dir\s*=|"lib_dir"\s*:)\s*"([^"]+)"', zig)
    if not match:
        sys.exit("Cannot locate the Zig libc headers using zig env")
    headers = Path(match[1]) / "libc/include"
    includes = ("aarch64-linux-gnu", "generic-glibc", "any-linux-any")
    linker = str(Path("scripts/zig-cc").absolute())
    return {
        "GIZLET_RAYLIB_LIB": str(runtime),
        "CC_aarch64_unknown_linux_gnu": linker,
        "CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER": linker,
        "BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu": " ".join(
            f'-isystem "{headers / folder}"' for folder in includes
        ),
    }


def build(target, crates):
    args = ["cargo", "rustc" if target == WEB else "build", "--bin", GAME,
            "--locked", "--release", "--target", target]
    env = os.environ.copy()
    if target == DEVICE:
        env.update(device_env())
        args.extend(["--features", "gizlet-os"])
    elif target == MAC:
        if sys.platform != "darwin":
            sys.exit("Build the Apple silicon package on macOS with Xcode command line tools")
    elif target == WEB:
        if not env.get("EMSDK") or not shutil.which("emcc"):
            sys.exit("Activate Emscripten 7.0.1 with source emsdk_env.sh before building for web")
        sysroot = Path(env["EMSDK"]) / "upstream/emscripten/cache/sysroot"
        env["BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten"] = f'--sysroot="{sysroot}"'
        env["EMCC_CFLAGS"] = "-sUSE_GLFW=3"
        args.append("--")
        for flag in (
            "--js-library", crates["gizlet-device-input"] / "web/src/emscripten.js",
            "-sUSE_GLFW=3", "-sMIN_WEBGL_VERSION=2", "-sMAX_WEBGL_VERSION=2",
            "-sENVIRONMENT=web", "-sSTACK_SIZE=4194304", "-sINITIAL_MEMORY=134217728",
            "-sALLOW_MEMORY_GROWTH=1", "-sFORCE_FILESYSTEM=1", "-sFS_DEBUG=1",
            "-sEXPORTED_FUNCTIONS=_main,_SetWindowSize",
            "-sEXPORTED_RUNTIME_METHODS=ENV,FS,addRunDependency,removeRunDependency",
            "-sINCOMING_MODULE_JS_API=canvas,preRun,preMainLoop,postMainLoop,onAbort",
        ):
            args.extend(["-C", f"link-arg={flag}"])
    subprocess.run(args, env=env, check=True)


def assemble(app, package, binaries, crates):
    target = package["target"]
    assets = Path("assets")
    if not assets.is_dir() or any(path.is_symlink() for path in assets.rglob("*")):
        sys.exit("Expected an assets/ tree of regular files without symlinks")
    shutil.copytree(assets, app / "assets")
    notices = app / "licenses"
    notices.mkdir()
    shutil.copyfile("LICENSE", notices / "Windbell-Isle.txt")
    for name in ("glam", "serde", "serde_core", "serde_json", "itoa", "memchr", "zmij", "libc"):
        if name not in crates:
            continue
        for source in crates[name].glob("LICENSE*"):
            if source.is_file():
                shutil.copyfile(source, notices / f"{name}-{source.name}.txt")
    shutil.copyfile(crates["gizlet-device-input"] / "LICENSE", notices / "gizlet-device-input.txt")
    if target != DEVICE:
        shutil.copyfile(crates["raylib-sys"] / "raylib/LICENSE", notices / "raylib.txt")
    if target == WEB:
        for name in ("index.html", "player.css", "player.js", "saves.js"):
            shutil.copyfile(Path("web") / name, app / name)
        for name in (f"{GAME}.js", GAME.replace("-", "_") + ".wasm"):
            shutil.copyfile(binaries / name, app / name)
        files = sorted(path.relative_to(app).as_posix() for path in (app / "assets").rglob("*") if path.is_file())
        (app / "assets.json").write_text(json.dumps(files) + "\n", encoding="utf-8")
    else:
        entry = app / package["entry"]
        entry.parent.mkdir()
        shutil.copyfile(binaries / GAME, entry)
        entry.chmod(0o755)


def archive(app, spec, package):
    fields = ("id", "version", "kind", "category", "platform", "runtime", "name", "names",
              "description", "descriptions", "color")
    manifest = {key: spec[key] for key in fields}
    manifest.update(package, schema=3, icon="icon.png")
    shutil.copyfile(spec["icon"], app / manifest["icon"])
    (app / "manifest.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n",
    )
    files = sorted((path for path in app.rglob("*") if path.is_file()), key=Path.as_posix)
    checksums = app / "CHECKSUMS"
    with checksums.open("w", encoding="utf-8", newline="\n") as output:
        for path in files:
            with path.open("rb") as source:
                digest = hashlib.file_digest(source, "sha256").hexdigest()
            output.write(f"{digest}  {path.relative_to(app).as_posix()}\n")
    name = "{id}-{version}-{target}-{tier}.gzl".format_map(manifest)
    staging = app.parent / name
    with zipfile.ZipFile(staging, "w", compression=zipfile.ZIP_DEFLATED, allowZip64=False) as bundle:
        for path in [*files, checksums]:
            bundle.write(path, path.relative_to(app).as_posix())
    print(staging.replace(DIST / name))


def main(command, *targets):
    spec = tomllib.loads(Path("gizlet.toml").read_text(encoding="utf-8"))
    packages = {item["target"]: item for item in spec["packages"]}
    if command in ("serve-web", "test-web"):
        if not (DIST / "web/index.html").is_file():
            sys.exit(f"Build the game with ./scripts/dev.sh web before running {command}")
        _, crates = cargo_paths(WEB)
        sdk = crates["gizlet-device-input"] / "web/src"
        script = "web/preview.cjs" if command == "serve-web" else "web/playtest.cjs"
        os.execlp("node", "node", script, DIST / "web", sdk, *targets)
    if command == "web":
        targets = (WEB,)
    for target in targets or (DEVICE,):
        if target not in packages or target not in (DEVICE, WEB, MAC):
            sys.exit(f"Unsupported package target {target}. Choose from {', '.join(packages)}")
        if command == "package" and not Path(spec["icon"]).is_file():
            sys.exit(f"Missing package icon {spec['icon']}")
        binaries, crates = cargo_paths(target)
        build(target, crates)
        DIST.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=DIST) as work:
            app = Path(work) / ("web" if target == WEB else f"{GAME}-{target}")
            assemble(app, packages[target], binaries, crates)
            if command == "package":
                archive(app, spec, packages[target])
            destination = DIST / app.name
            if destination.exists():
                shutil.rmtree(destination)
            app.rename(destination)
            print(destination / packages[target]["entry"])


if __name__ == "__main__":
    try:
        main(*sys.argv[1:])
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
