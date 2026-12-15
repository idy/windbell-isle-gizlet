# Windbell Isle assets

- Editable Blender scenes and glTF exports live in art/. Each compact mesh starts with a little-endian u32 pivot count, float32 XYZ pivots and a u32 vertex count. Each vertex has float32 XYZ followed by sRGB bytes (wing) or float32 UV (actors), and a zero-based joint byte. At load time the courier receives normalized two-joint skin weights for the torso, elbow, hip, knee and scarf transitions.
- The portrait source is `art/portrait.blend`. Use Blender 4.5 with ImageMagick 7 and librsvg (`rsvg-convert`) on the path. Run `blender -b --factory-startup --disable-autoexec --python-exit-code 1 -P art/bake_portrait.py -- "$BUILD_DIR"` to regenerate the face sections and courier atlas. Run `python3 art/courier.py` to rebuild both courier meshes. Run `blender -b --factory-startup --python-exit-code 1 -P art/export_courier.py` to rebuild the full-body scene and GLB with its rig and eight actions.
- The harbor, landmarks, whale, crabs and terrain use geometry from src/props.rs and src/scenery.rs. The sea and spray use a procedurally painted tile. A single sun projection bakes shade from the island meshes and vegetation during loading. Music and effects are synthesized by src/audio.rs.
- Original artwork created with Codex image generation includes the cover, title, map, ending, bottle icon, outfit and NPC paintings, summer panorama in paint/clouds.png, material atlas in paint/coast.png and isolated plant sprites in paint/grove.png. The courier’s 2048×2048 atlas combines art/outfit.png with original face artwork in art/face.svg and orthographic Blender renders of the hair, plaits and pin. The HUD uses original graphics from store/ui.svg. Store screenshots come from the native game.
- GizletSans-Bold.ttf is the unmodified Gizlet OS Runtime 1 typeface, sourced from the runtime font distribution mirrored by [gizlet/rustcraft](https://github.com/gizlet/rustcraft/tree/main/assets/fonts). SHA-256 2f182eb33467b60ebb9d7d3ee29a05648542556113162be036853f16fdbd9313. Its Atkinson Hyperlegible Next and Noto Sans CJK SC components use SIL OFL 1.1. Phosphor icons use MIT. See fonts/NOTICE.txt and the accompanying license files.
- The runtime first checks GIZLET_FONT_DIR. The bundled copy supports desktops, the web player and handhelds without the system typeface.

## CC0 character geometry

The courier uses the head proportions of the [Chibi Anime Base Mesh by Mint](https://mint.gg/free-3d-models/chibi-anime-base-mesh) under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). The source GLB has SHA-256 `e6b44997ac1ed146cdd280cec034e003430b20bd7aff0a38ac35615c1cae26cf`. The fit samples the head width and depth at 23 heights and transfers them to the VRoid facial topology, retaining 41 expression targets and the closed smile. The crown, braided hair, gold whale, scarf, cape and pin were modeled for Windbell Isle. The portrait uses the VRoid eye and skin textures with a warm iris tint and vertex-painted cheek color.

`art/chibi-head.blend` and `art/chibi-head.glb` are the reusable CC0 head with eyes, scalp, and expression controls. The game uses the simplified profiles from the clothed scene. To repeat the original fit, run the commands below before the regular atlas bake, using a scratch directory and the exact source GLB.

```sh
git show v1.0.2:art/portrait.blend > "$BUILD_DIR/original.blend"
curl -fL https://mint.gg/free-3d-models/download/chibi-anime-base-mesh -o "$BUILD_DIR/chibi.glb"
blender -b --factory-startup --disable-autoexec --python-exit-code 1 -P art/fit_chibi.py -- "$BUILD_DIR/original.blend" "$BUILD_DIR/chibi.glb"
```

`art/shared_head.py` uses the child profile in `art/profile.json` for both the courier and Minnow. Their face vertices share the same proportions. Minnow's hat, hair and head sit lower over the collar and his own atlas supplies the blue eyes. The adult profile in `art/adult-profile.json` is the original `art/profile.json` from tag `v1.0.2`. His mother uses that silhouette with continuous skin across the painted eye sockets and a closed chin. Rebuilding the child portrait leaves this adult profile intact. `art/plaits.py` builds the courier's two hair meshes. The portrait scene stays in the source tree. The game samples the face and smile layers of `art/face.svg` from the atlas and moves the eyelids, gaze, brows and jaw using the compact expression rig. The exported courier GLB shows the resting expression and eight skeletal actions. Its face only animates in the game.

Thanks to **VRoid Project / pixiv**, creators of the VRoid Studio base model おんなのこ１ロング, dedicated under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). See [the publisher's conditions for base models](https://vroid.pixiv.help/hc/en-us/articles/4402614652569) and the [exact archived VRM](https://github.com/GY19A/jev-stage/blob/14168affb0c187441c0fe5fe3e67fbaaa4b6d2cb/static/vrm/anime_girl.vrm). SHA-256 `6f7bd88c229e5eb5b4a789fb79bc8072d701cbe7a113f8cdc64c28e8032d7868`. The embedded VRM metadata also identifies this specific model as CC0.

To reproduce the adaptation, run `python3 art/retarget.py path/to/anime_girl.vrm` before building the courier. The script converts 15 shape keys plus the neutral face into the compact control points in models/facial.rig. The game blends eyelid contours, brows, lips and jaw displacement. It adds its own gaze, blinking and action timing in src/expression.rs. Only the adapted data ships with the game.

Minnow and his mother use the retargeted VRoid body geometry with original clothes, hair and accessories. Run these commands in Blender 4.5. The build directory holds the body meshes for Minnow.

```sh
blender -b --factory-startup --python-exit-code 1 -P art/minnow_body.py -- "$VRM" "$BUILD_DIR"
blender -b --factory-startup --python-exit-code 1 -P art/minnow.py -- "$BUILD_DIR"
blender -b --factory-startup --python-exit-code 1 -P art/skipper.py -- "$VRM" assets/paint/skipper.png .
```
