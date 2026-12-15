"""Fit the original eyelid and mouth topology to the child sculpt, retaining all morphs."""

import sys
from hashlib import sha256
from math import exp
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(ART))
from shared_head import cut, face_surface, registration

MINT = "e6b44997ac1ed146cdd280cec034e003430b20bd7aff0a38ac35615c1cae26cf"
PORTRAIT = "dd517cc8e06b156f66d136aa9a66516e41168f15d9a3ea62abb70741037de789"


def template(path):
    if sha256(path.read_bytes()).hexdigest() != MINT:
        raise ValueError("Expected the CC0 Chibi Anime Base Mesh")
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(path))
    model = next(obj for obj in bpy.context.scene.objects if obj.type == "MESH")
    measurements = []
    for level in [
        -36,
        -22,
        -8,
        6,
        20,
        37,
        55,
        75,
        100,
        125,
        150,
        180,
        215,
        250,
        290,
        350,
        425,
        500,
        590,
        690,
        780,
        860,
        910,
    ]:
        slices = cut([(model.data, {0})], level)
        width = sum(max(sign * x for span in slices for x, _ in span) for sign in [-1, 1]) * 0.5
        middle = max(depth for span in slices for x, depth in span if abs(x) < 0.16 * width)
        measurements.append((level, width, middle))
    return measurements


def ease(start, end, value):
    scale = min(1.0, max(0.0, (value - start) / (end - start)))
    return scale * scale * (3.0 - 2.0 * scale)


def shape(geometry, reference, head):
    source = geometry.data
    ears = set()
    if head:
        ears = {index for poly in source.polygons if poly.material_index == 8 for index in poly.vertices}

    def fit(position, index):
        east, back, up = position * 1000.0
        depth = -back
        if index in ears:
            return Vector((east * 1.06, back, up * 0.90 - 4)) * 0.001
        (width,) = registration(reference, up)
        level = (up + 81.5) * 5.40 - 37
        mint_width, mint_depth = registration(sections, level)
        face_width = mint_width * (0.141 + 0.006 * ease(-42.0, -68.0, up))
        weight = ease(50, 13, up)
        factor = 1.0 + (min(1.32, face_width / max(width, 1.0)) - 1.0) * weight
        outer = min(1.0, abs(east) / max(width, 0.5))
        muzzle = exp(-(((up + 62.0) / 11) ** 2)) * ease(41, 21, abs(east)) * ease(32, 68, depth)
        eye = ease(-49.0, -34.0, up) * ease(10.0, -7.0, up) * ease(13.0, 45.0, depth)
        shape = 1.0 + (factor - 1.0) * (0.27 + 0.73 * ease(0.16, 0.95, outer))
        offset = east * ((1.0 - eye) * shape + eye * 1.051) * (1.0 - 0.32 * muzzle)
        new_height = registration(
            [
                (-100, -85),
                (-90.65, -81.4),
                (-87, -81.1),
                (-84, -80.1),
                (-81, -78.55),
                (-74, -72.0),
                (-62, -61.0),
                (-55, -56.0),
                (-45, -50.0),
                (-37, -44.0),
                (-24, -29.8),
                (-7, -10.0),
                (5, 3.0),
                (22, 22.0),
                (105, 105.0),
            ],
            up,
        )[0]
        front = ease(19.0, 65.0, depth)
        plane = mint_depth * 0.156
        surface = depth + (0.18 * (plane - depth) * ease(-80, -51, up) - 2.0) * weight * front
        socket = exp(-(((up + 25.0) / 20.0) ** 2) - ((abs(east) - 34.0) / 25.0) ** 2)
        surface += 11.5 * socket * ease(16.0, 43.0, depth)
        # Preserve the moving lids and inside of the mouth. Bring the skin
        # between them onto the same arc as the game mesh.
        jaw = ease(-37, -46, new_height) * ease(-82, -74, new_height)
        mask = jaw * ease(32, 64, depth) * ease(1.0, 0.63, outer)
        surface += 0.9 * mask * (face_surface(offset, new_height) - surface)
        new_height += 1.95 * min(1.0, (east / 22.0) ** 2) * ease(-70, -84, up)
        new_height += min(4.2, ((depth - 57.0) / 14.0) ** 2) * ease(-72, -87, up)
        return Vector((offset, -surface, new_height)) * 0.001

    basis = [vertex.co.copy() for vertex in source.vertices]
    result = [fit(point, index) for index, point in enumerate(basis)]
    neighbours = [set() for point in result]
    for edge in source.edges:
        first, last = edge.vertices
        neighbours[first].add(last)
        neighbours[last].add(first)
    if head:
        skin = {index for poly in source.polygons if poly.material_index == 7 for index in poly.vertices}
        for _ in range(2):
            moved = result.copy()
            for index in skin:
                point = result[index]
                east, back, up = point * 1000.0
                protect = ease(-39, -49, up) * max(ease(15, 34, abs(east)), ease(-68, -78, up))
                if protect and len(neighbours[index]) >= 4:
                    average = sum((result[other] for other in sorted(neighbours[index])), Vector()) / len(
                        neighbours[index]
                    )
                    moved[index] = point.lerp(average, 0.38 * protect)
            result = moved
        shift = [point - fit(basis[index], index) for index, point in enumerate(result)]
    if source.shape_keys:
        for key in source.shape_keys.key_blocks:
            for index, datum in enumerate(key.data):
                datum.co = fit(datum.co, index) + shift[index] if head else fit(datum.co, index)
    blush = source.color_attributes.get("Flush")
    if blush:
        for datum, position in zip(blush.data, result):
            east, back, up = position * 1000.0
            amount = exp(-(((abs(east) - 41) / 14) ** 2) - ((up + 51) / 8.0) ** 2) if back < -40 else 0.0
            lip = exp(-((east / 11) ** 2) - ((up + 61) / 3.0) ** 2) if back < -63 else 0.0
            datum.color = (1.0, 1.0 - 0.32 * amount - 0.42 * lip, 1.0 - 0.23 * amount - 0.25 * lip, 1.0)
    for vertex, target in zip(source.vertices, result):
        vertex.co = target
    source.update()
    if source.validate():
        raise ValueError("Unexpected topology correction")


original, blank = map(Path, sys.argv[sys.argv.index("--") + 1 :])
sections = template(blank)
if sha256(original.read_bytes()).hexdigest() != PORTRAIT:
    raise ValueError("Expected the Windbell Isle 1.0.2 portrait")
bpy.ops.wm.open_mainfile(filepath=str(original), load_ui=False, use_scripts=False)
face = bpy.data.objects["Face"]
scalp = bpy.data.objects["Scalp"]
reference = []
for height in [
    -90.65,
    -89,
    -87,
    -85,
    -83,
    -81,
    -78,
    -75,
    -71,
    -68,
    -65,
    -62,
    -57,
    -53,
    -49,
    -45,
    -40,
    -35,
    -30,
    -24,
    -16,
    -8,
    0,
    10,
    23,
    38,
    50,
    64,
    83,
    96,
]:
    contour = cut([(face.data, {1, 7}), (scalp.data, {0})], height)
    width = min(max(sign * x for pair in contour for x, _ in pair) for sign in [-1, 1])
    reference.append((height, width))
for item in [face, scalp]:
    shape(item, reference, item == face)
face["Silhouette"] = "Mint • Chibi Anime Base Mesh (CC0)"
face["Template_SHA256"] = MINT
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(ART / "portrait.blend"), compress=True)
