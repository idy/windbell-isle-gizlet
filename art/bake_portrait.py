"""Bake the packed VRoid expressions, hair and plaits into the courier's single atlas."""

import subprocess
import sys
from math import pi
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ART))
from shared_head import build_profile

OUTPUT = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
OUTPUT.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.open_mainfile(filepath=str(ART / "portrait.blend"), load_ui=False, use_scripts=False)
scene = bpy.context.scene
scene.render.use_compositing = False
scene.render.film_transparent = True
scene.render.resolution_percentage = 100
scene.cycles.samples = 20
scene.cycles.seed = 647
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
bpy.data.objects["Tilt"].rotation_euler = (0, 0, 0)
face = bpy.data.objects["Face"]
build_profile(face.data, bpy.data.objects["Scalp"].data)
if "--profile-only" in sys.argv:
    sys.exit(0)
controls = face.data.shape_keys.key_blocks
camera = scene.camera


def shot(name, layers, center, pixels, scale, background, rear=False, side=False):
    for item in scene.objects:
        if item.type == "MESH":
            item.hide_render = not any(layer.name[:2] in layers for layer in item.users_collection)
    scene.render.resolution_x = scene.render.resolution_y = pixels
    camera.data.ortho_scale = pixels * 0.001 / scale
    camera.location = (0, 1.2 if rear else -1.2, center * 0.001)
    if name == "whale":
        camera.location.x = 0.058
    camera.rotation_euler = (pi / 2, 0, pi if rear else 0)
    if side:
        camera.location = (1.2, 0, center * 0.001)
        camera.rotation_euler = Vector((-1, 0, 0)).to_track_quat("-Z", "Y").to_euler()
    scene.render.filepath = str(OUTPUT / (name + ".png"))
    bpy.ops.render.render(write_still=True)
    subprocess.run(
        [
            "magick",
            scene.render.filepath,
            "-background",
            background,
            "-alpha",
            "remove",
            "-alpha",
            "off",
            str(OUTPUT / (name + "-rgb.png")),
        ],
        check=True,
    )


shot("face", ["01"], 0, 1024, 5, "#fad7c6")
controls["MTH_Fun"].value = 0
controls["BRW_Fun"].value = 0
controls["Smile_Closed"].value = 1
shot("smile", ["01"], 0, 512, 2.5, "#fad7c6")
shot("fringe", ["02", "03"], 21, 512, 2.1, "#554e97")
shot("nape", ["02", "03"], 21, 512, 2.1, "#474082", rear=True)
shot("plaits", ["04"], -100, 512, 2, "#6f62ac")
shot("temple", ["02", "03"], 18, 512, 2, "#524c95", side=True)
shot("whale", ["05"], 31, 512, 4, "#ffbe24")
subprocess.run(
    [
        "magick",
        str(OUTPUT / "plaits-rgb.png"),
        "(",
        str(OUTPUT / "whale-rgb.png"),
        "-crop",
        "176x146+168+183",
        "+repage",
        ")",
        "-geometry",
        "+168+183",
        "-composite",
        str(OUTPUT / "accessories.png"),
    ],
    check=True,
)
tiles = [str(OUTPUT / (name + "-rgb.png")) for name in ("fringe", "nape", "smile")]
tiles.append(str(OUTPUT / "accessories.png"))
subprocess.run(
    [
        "magick",
        str(ART / "outfit.png"),
        "(",
        str(OUTPUT / "temple-rgb.png"),
        "-background",
        "white",
        "-gravity",
        "north",
        "-extent",
        "512x1024",
        "+gravity",
        ")",
        "+append",
        "(",
        str(OUTPUT / "face-rgb.png"),
        "(",
        "(",
        *tiles[:2],
        "+append",
        ")",
        "(",
        *tiles[2:],
        "+append",
        ")",
        "-append",
        ")",
        "+append",
        ")",
        "-append",
        "-strip",
        "-depth",
        "8",
        "PNG24:" + str(ART.parent / "assets/paint/courier.png"),
    ],
    check=True,
)
