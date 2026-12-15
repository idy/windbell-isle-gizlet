# Windbell Isle · 风铃屿

![A traveler on the cliffs watching the whale kite](store/cover.png)

Minnow is waiting for a boat. Help a whale kite catch the wind, ring the bells in any order and play the melody that brings the fleet back to the pier. Explore after the finale to find the second kite and all three stamina shards.

This self-contained single-player adventure runs offline on Gizlet OS Runtime 1 and Apple silicon. A WebGL 2 version shares the Rust game, visuals and synthesized score. The title menu switches between English and Simplified Chinese.

[Gizlet Store](https://gizlet.io/github.com/idy/windbell-isle-gizlet) · [Releases](https://github.com/idy/windbell-isle-gizlet/releases)

## Play

Start with the little windwheel at your left. Catch a gust, face the whale and use the bottle again. A full bottle stops the wheel you borrowed from. Drop the gust in midair for a boost. The map points you to your next landmark. A different order of bells gives you a different tune.

| Action | Gizlet | Default keyboard |
| --- | --- | --- |
| Move or choose | Left stick or D-pad | Arrows or WASD |
| Turn and look | Right stick, L/R | Q/E to turn, R/F to tilt |
| Face forward | Select | O |
| Confirm, jump, hold to climb, tap in air to glide | A | Space, Enter or K |
| Back, dodge, release grip or fold wings | B | J or Backspace |
| Shove a crab or ride from a bell | X | I |
| Catch or release a gust | Y | U |
| Pause, save and check the route map | Start | P |

Gizlet device-input applies the player's controller settings. The launcher supplies `GIZLET_LANG`, `GIZLET_SAVE_DIR` and optionally `GIZLET_FONT_DIR`. Outside a launcher, the native game saves at checkpoints in `~/Library/Application Support/Windbell Isle/voyage.json` on macOS or `~/.local/share/windbell-isle/voyage.json` on Linux. In the web player the save stays in the player's storage. Continuing restores a safe ledge, the bell order, shortcuts, shards and kite progress. The bottle starts empty.

## Development

Use Rust stable (edition 2021, tested with 1.100), CMake, a C/C++ compiler and libclang. On macOS install Xcode Command Line Tools and CMake. On Ubuntu install build-essential, cmake, libclang-dev, libgl1-mesa-dev, libx11-dev, libxcursor-dev, libxi-dev, libxinerama-dev and libxrandr-dev. Cargo builds desktop raylib 6 from raylib-sys. Run from the checkout root.

```sh
./scripts/dev.sh build
./scripts/dev.sh run --release
./scripts/dev.sh test
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

The native capture mode renders actual game frames in a hidden window without reading or replacing your save. Set `WIND_CAPTURE` to an output directory and optionally set `WIND_SIZE=640x480` or `GIZLET_LANG=en`. The default 1024×768 captures named harbor, story, friend, mill, falls and tide supply the Store screenshots. With `WIND_REEL=1` capture mode writes a 30 Hz animation review sequence of raw RGBA frames instead of PNGs.

Set `WIND_PROFILE=3600` and use the Runtime 1 gizlet-run wrapper from the package directory on R36MAX2 and R36S. Each steady view warms up for 30 frames. For requests of 3,600 frames or more on the handheld, sampling continues until both the requested count and 60 seconds have elapsed. Shorter requests run a smoke test. An invalid value exits before opening the player save. Allow about 11–12 minutes per device. Set `WIND_PROFILE_AUDIO=1` to exercise the audio callback on desktop. Audio is checked automatically on handhelds.

The run covers the first gust, moving and locked bridges, gliding, mixed crab states, fast panning, a checkpoint write, and the third bell through the ride back and first updraft. A rolling 18-frame median of work time plus overrun selects a busy view for pause and resume. The trace includes the lead-in, the paused interval and the first 36 frames after resuming.

Each run creates a fresh directory under `WIND_PROFILE_DIR`, falling back to `GIZLET_SAVE_DIR` and then the system temporary directory. It writes and reads back isolated test saves there. The printed path contains `frames.csv` in frame order. Inspect it for periodic spikes. `work_ms` is elapsed time from input polling to just before EndDrawing, including CPU work and any waits during submission. `frame_ms` also includes EndDrawing. The handheld run fails above 16.8 ms average or 18 ms worst in any scene. Desktop runs enforce the drawing budgets only.

Gizlet OS uses a 448×336 framebuffer, static indexed geometry, and a 1,980-triangle courier. Active frames target at most 18,000 triangles, 30 draws and 480 dynamic overlay vertices. The map stops the 3D pass and uses at most 1,760 dynamic vertices. The web player renders at 1024×768 and the desktop at 1792×1344 with more detailed character meshes. Use `WIND_LITE=1` to capture the portable rendering path on desktop. Profiling automatically selects this path.

## Packages

Set `PYTHON` to a Python 3.11+ interpreter. For the handheld install Zig 0.17.1, add the Rust aarch64-unknown-linux-gnu target and point `GIZLET_RAYLIB_LIB` at the directory containing Runtime 1's AArch64 libraylib.so. The workflow builds the library from the pinned gizlet/os source. For browser play install and activate Emscripten 7.0.1, add the wasm32-unknown-emscripten Rust target, then source emsdk_env.sh. The Apple silicon package builds on macOS.

```sh
./scripts/dev.sh package
./scripts/dev.sh package aarch64-apple-darwin
./scripts/dev.sh package wasm32-unknown-emscripten
./scripts/dev.sh serve-web 8080
```

The packages in `dist/` include a manifest, application files and SHA-256 checksums. Run `npm ci --prefix web`, `web/node_modules/.bin/playwright install chromium` and `./scripts/dev.sh test-web` for the local browser tests. The Store workflow publishes development packages on main and stable packages on a matching version tag.

## Source

- `src/game.rs`, `src/world.rs` and `src/playthrough.rs` hold the story, controls, collisions and input-driven routes.
- `src/main.rs`, `src/ui.rs`, `src/saves.rs` and `src/audio.rs` handle the game loop, interface, storage and audio.
- `src/motion.rs`, `src/expression.rs` and `src/crab.rs` animate the characters with pose blending, arm IK, foot placement and a retargeted face rig.
- `src/mesh.rs`, `src/props.rs`, `src/scenery.rs`, `src/landscape.rs`, `src/sun.rs`, `src/render.rs`, `src/gpu.rs` and `src/shaders/` build, light and draw the island.
- `art/` contains the Blender scenes and GLB exports. [The child head](art/chibi-head.blend) has 42 expression controls. `art/shared_head.py` gives the courier and Minnow the same child face. His mother uses the original adult profile from version 1.0.2. The game loads the compact assets in `assets/`. The `pier` capture checks the courier from the front in the gameplay camera.
- `gizlet.toml`, `store/`, `scripts/` and `web/` describe and build the three storefront packages.

See [asset origins](assets/ASSETS.md) and [license](LICENSE) for credits and terms.
