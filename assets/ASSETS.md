# Windbell Isle assets

- Editable Blender scenes and glTF exports live in art/. Each compact mesh starts with a little-endian u32 pivot count, float32 XYZ pivots and a u32 vertex count. Each vertex has float32 XYZ followed by sRGB bytes (wing) or float32 UV (actors), and a zero-based joint byte. At load time the courier receives normalized two-joint skin weights for the torso, elbow, hip, knee and scarf transitions.
- Run `python3 art/courier.py` from the source checkout to rebuild both player meshes from the shared CityCart face, hair locks, draped cape and hand-placed UVs. Run `blender -b --factory-startup --python-exit-code 1 -P art/export_courier.py` with Blender 4.5 to rebuild the editable HD scene and GLB with its rig, atlas and eight actions.
- The harbor, landmarks, whale, crabs and terrain use geometry from src/props.rs and src/scenery.rs. The sea and spray use a procedurally painted tile. A single sun projection bakes shade from the island meshes and vegetation during loading. Music and effects are synthesized by src/audio.rs.
- Original artwork created with Codex image generation includes the cover, title, map, ending, bottle icon, actor textures in paint/, summer panorama in paint/clouds.png, material atlas in paint/coast.png and isolated plant sprites in paint/grove.png. The courier's 2048×2048 atlas places art/outfit.png at (0,0) and art/head.png at (0,1024). The HUD uses original graphics from store/ui.svg. Store screenshots come from the native game.
- GizletSans-Bold.ttf is the unmodified Gizlet OS Runtime 1 typeface, sourced from the runtime font distribution mirrored by [gizlet/rustcraft](https://github.com/gizlet/rustcraft/tree/main/assets/fonts). SHA-256 2f182eb33467b60ebb9d7d3ee29a05648542556113162be036853f16fdbd9313. Its Atkinson Hyperlegible Next and Noto Sans CJK SC components use SIL OFL 1.1. Phosphor icons use MIT. See fonts/NOTICE.txt and the accompanying license files.
- The runtime first checks GIZLET_FONT_DIR. The bundled copy supports desktops, the web player and handhelds without the system typeface.

## CC0 character geometry

All three characters use the same [CityCart sculpt](https://github.com/idy/citycart/blob/908b54ad1d0a0d574e86734b9712e8a79523851a/scripts/blender/racer_face.py) by Yan. Its creator has also released the neutral head under CC0 1.0. The CityCart scripts remain under MIT. The input `art/citycart-face.glb` is the neutral output of [build_face_studio.py](https://github.com/idy/citycart/blob/908b54ad1d0a0d574e86734b9712e8a79523851a/scripts/blender/build_face_studio.py) in Blender 4.5. Its SHA-256 is `690c7f40614651dbdc02f68719da10a7384fd26163036d5c205122bab30320dd`. The original racer textures and costumes are separate.

`art/shared_head.py` slices the neutral mesh at the same heights for each actor, then samples the outer surface for both levels of detail. Each character has its own atlas coordinates, proportions and hair. Minnow’s hair covers the rear of the head, so he only needs the front strip. These samples are baked into the regular character meshes before packaging.

Thanks to **VRoid Project / pixiv**, creators of the VRoid Studio base model おんなのこ１ロング, dedicated under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). See [the publisher's conditions for base models](https://vroid.pixiv.help/hc/en-us/articles/4402614652569) and the [exact archived VRM](https://github.com/GY19A/jev-stage/blob/14168affb0c187441c0fe5fe3e67fbaaa4b6d2cb/static/vrm/anime_girl.vrm). SHA-256 `6f7bd88c229e5eb5b4a789fb79bc8072d701cbe7a113f8cdc64c28e8032d7868`. The embedded VRM metadata also identifies this specific model as CC0.

To reproduce the adaptation, run `python3 art/retarget.py path/to/anime_girl.vrm` before building the courier. The script converts 15 shape keys plus the neutral face into the compact control points in models/facial.rig. The game blends eyelid contours, brows, lips and jaw displacement. It adds its own gaze, blinking and action timing in src/expression.rs. Only the adapted data ships with the game.

Minnow and his mother use the retargeted VRoid body geometry with original clothes, hair and accessories. Run these commands in Blender 4.5. The build directory holds the body meshes for Minnow.

```sh
blender -b --factory-startup --python-exit-code 1 -P art/minnow_body.py -- "$VRM" "$BUILD_DIR"
blender -b --factory-startup --python-exit-code 1 -P art/minnow.py -- "$BUILD_DIR"
blender -b --factory-startup --python-exit-code 1 -P art/skipper.py -- "$VRM" assets/paint/skipper.png .
```
