"""Retarget the CC0 VRoid body with Blender -b -P art/minnow_body.py -- avatar.vrm output."""

from hashlib import sha256
import json
from math import cos, hypot, sin
from pathlib import Path
from struct import Struct, unpack_from
import sys

import bmesh
import bpy
from mathutils import Vector


BASE = "6f7bd88c229e5eb5b4a789fb79bc8072d701cbe7a113f8cdc64c28e8032d7868"
VERTEX = Struct("<5fB")
COLLAR_HEIGHT = 0.73
SOLE_ROW = 1170
PIXELS_PER_MM = (SOLE_ROW - 520) / (COLLAR_HEIGHT * 1000)
JOINTS = [
    (0, 0, 0), (0, COLLAR_HEIGHT, 0), (0.104, 0.678, 0), (-0.104, 0.678, 0),
    (0.072, 0.433, 0), (-0.072, 0.433, 0), (0, 0, 0), (0, 0, 0),
    (0.075, 0.242, 0.009), (-0.075, 0.242, 0.009),
] + [(0, 0, 0)] * 5


def read_body(path):
    data = path.read_bytes()
    if sha256(data).hexdigest() != BASE:
        raise ValueError("Expected the CC0 VRoid base used by art/retarget.py")
    end = 20 + unpack_from("<I", data, 12)[0]
    document = json.loads(data[20:end])
    if document["extensions"]["VRM"]["meta"]["licenseName"] != "CC0":
        raise ValueError("Expected a CC0 model")

    def read(index):
        accessor = document["accessors"][index]
        view = document["bufferViews"][accessor["bufferView"]]
        offset = end + 8 + view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        record = Struct({5126: "<3f", 5123: "<H", 5125: "<I"}[accessor["componentType"]])
        return record.iter_unpack(memoryview(data)[offset:offset + record.size * accessor["count"]])

    body = next(mesh for mesh in document["meshes"] if mesh["name"] == "Body.baked")
    skin, feet, hands = body["primitives"][:3]
    positions = read(skin["attributes"]["POSITION"])
    points = [(-east * 1000, height * 1000, -depth * 1000) for east, height, depth in positions]
    faces = []
    for primitive in (skin, feet, hands):
        corners = (points[index] for index, in read(primitive["indices"]))
        faces.extend(zip(corners, corners, corners))
    return faces


def cut(mesh, axis, level, direction=0):
    plane = Vector()
    plane[axis] = level
    normal = Vector()
    normal[axis] = 1
    bmesh.ops.bisect_plane(mesh, geom=[*mesh.verts, *mesh.edges, *mesh.faces], dist=0.0001,
                           plane_co=plane, plane_no=normal, clear_inner=direction > 0,
                           clear_outer=direction < 0)


def section(faces, select, axis, low, high, seams=(), shoulders=False):
    mesh = bmesh.new()
    vertices = {}
    for face in faces:
        if not all(map(select, face)):
            continue
        for point in face:
            if point not in vertices:
                vertices[point] = mesh.verts.new(point)
        mesh.faces.new([vertices[point] for point in face])
    bmesh.ops.remove_doubles(mesh, verts=list(mesh.verts), dist=0.005)
    cut(mesh, axis, low, 1)
    cut(mesh, axis, high, -1)
    if shoulders:
        for limit in (-94, 94):
            cut(mesh, 0, limit)
        excess = [vertex for vertex in mesh.verts if vertex.co.y > 910 and abs(vertex.co.x) > 94.001]
        bmesh.ops.delete(mesh, geom=excess, context="VERTS")
    start = min(mesh.verts, key=lambda vertex: vertex.co[axis])
    connected = set()
    stack = [start]
    while stack:
        current = stack.pop()
        if current not in connected:
            connected.add(current)
            stack.extend(edge.other_vert(current) for edge in current.link_edges)
    bmesh.ops.delete(mesh, geom=[vertex for vertex in mesh.verts if vertex not in connected], context="VERTS")
    for level in seams:
        cut(mesh, axis, level)
    bmesh.ops.holes_fill(mesh, edges=[edge for edge in mesh.edges if edge.is_boundary])
    if any(not edge.is_manifold for edge in mesh.edges):
        raise ValueError("Unclosed VRoid section")
    bmesh.ops.triangulate(mesh, faces=list(mesh.faces))
    return mesh


def profile(rows, level):
    for left, right in zip(rows, rows[1:]):
        if level <= right[0]:
            fraction = max(0, (level - left[0]) / (right[0] - left[0]))
            return tuple(start + fraction * (end - start) for start, end in zip(left[1:], right[1:]))
    return rows[-1][1:]


def simplify(mesh, target):
    bmesh.ops.dissolve_degenerate(mesh, dist=0.0001, edges=list(mesh.edges))
    bmesh.ops.triangulate(mesh, faces=list(mesh.faces))
    bmesh.ops.recalc_face_normals(mesh, faces=list(mesh.faces))
    source = bpy.data.meshes.new("Minnow")
    mesh.to_mesh(source)
    mesh.free()
    model = bpy.data.objects.new("Minnow", source)
    bpy.context.scene.collection.objects.link(model)
    modifier = model.modifiers.new("Silhouette", "DECIMATE")
    modifier.use_collapse_triangulate = True
    modifier.ratio = min(1, target / len(source.polygons))
    graph = bpy.context.evaluated_depsgraph_get()
    for attempt in range(5):
        graph.update()
        result = model.evaluated_get(graph).data
        if len(result.loop_triangles) <= target:
            break
        modifier.ratio *= (target - 1) / len(result.loop_triangles)
    else:
        raise ValueError(f"Could not decimate to {target} triangles")
    triangles = [tuple(result.vertices[index].co.copy() for index in face.vertices)
                 for face in result.loop_triangles if face.area > 0.0001]
    bpy.data.objects.remove(model, do_unlink=True)
    bpy.data.meshes.remove(source)
    return triangles


def rounded(across, forward, strength):
    radius = hypot(across, forward)
    if radius < 0.0001:
        return 0, 0
    scale = 1 + strength * (1 / radius - 1)
    return across * scale, forward * scale


def torso(faces):
    mesh = section(faces, lambda point: point[1] < 910 or abs(point[0]) < 145,
                   1, 642, 1054, shoulders=True)
    rows = [
        (642, 120, 0, 63, 377, 127, 82),
        (660, 118, 1, 68, 397, 139, 94),
        (690, 110, 4, 72, 424, 145, 102),
        (730, 99, 19, 70, 474, 137, 104),
        (790, 76, 37, 58, 518, 126, 98),
        (850, 75, 36, 58, 554, 123, 98),
        (910, 86, 27, 70, 602, 111, 92),
        (950, 90, 13, 62, 645, 103, 84),
        (985, 94, 4, 52, 686, 106, 78),
        (1010, 94, 0, 42, 712, 92, 67),
        (1020, 82, -8, 30, 723, 78, 55),
        (1030, 44, -9, 26, 730, 55, 43),
        (1040, 30, -7, 26, 742, 37, 35),
        (1054, 27, -5, 27, 765, 34, 34),
    ]
    for vertex in mesh.verts:
        east, level, depth = vertex.co
        radius, center, span, height, width, thick = profile(rows, level)
        side, front = rounded(east / radius, (depth - center) / span, 0.91)
        vertex.co = (side * width, height, front * thick)
    for iteration in range(4):
        bmesh.ops.smooth_vert(mesh, verts=[vertex for vertex in mesh.verts if 665 < vertex.co.y < 736],
                              factor=0.45, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    return mesh


def arm(faces):
    mesh = section(faces, lambda point: point[1] > 915, 0, 93, 535, (196, 205, 217, 219))
    rows = [
        (93, 987, -2, 79, 695, 0, 1.01),
        (110, 987, -2, 96, 683, 0, 1.46),
        (148, 986, -2, 122, 650, 0, 1.91),
        (179, 986, -1, 142, 622, 1, 2.10),
        (196, 988, -1, 150, 609, 2, 2.23),
        (205, 988, -1, 154, 603, 2, 2.47),
        (217, 987, -2, 164, 590, 3, 2.53),
        (219, 987, -2, 165, 589, 3, 1.47),
        (250, 987, -4, 176, 572, 5, 1.50),
        (290, 987, -2, 192, 549, 8, 1.32),
        (360, 988, 4, 216, 515, 14, 1.47),
        (401, 987, 9, 232, 494, 18, 1.54),
        (430, 985, 12, 244, 481, 23, 1.32),
        (460, 986, 16, 257, 467, 28, 1.08),
        (529, 989, 16, 289, 445, 33, 0.94),
    ]
    for vertex in mesh.verts:
        along, upper, forward = vertex.co
        middle, axis, east, height, depth, scale = profile(rows, along)
        twist = min(1, max(0, (along - 240) / 185)) * -1.22
        thumb = max(0, forward - 40)
        forward -= thumb * 0.53
        height -= thumb * 0.27
        upper += (upper - middle) * min(0.58, max(0, (along - 420) / 92))
        across = scale * ((upper - middle) * cos(twist) + (forward - axis) * sin(twist))
        front = scale * ((forward - axis) * cos(twist) - (upper - middle) * sin(twist))
        vertex.co = (east + across * 0.82, height + across * 0.572, depth + front)
    return mesh


def leg_point(vertex, rows):
    east, level, depth = vertex.co
    origin, axis, span, radius, center, height, forward, width, thick = profile(rows, level)
    side, front = rounded((east - origin) / span, (depth - axis) / radius, 0.7)
    vertex.co = (center + side * width, height, forward + front * thick)


def thigh(faces):
    mesh = section(faces, lambda point: point[0] > 0, 1, 339, 605, (472, 474, 501, 503, 571))
    rows = [
        (339, 48, -19, 29, 36, 76, 207, 6, 30, 35),
        (380, 47, -11, 30, 38, 75, 242, 9, 41, 46),
        (450, 50, -2, 34, 42, 72, 288, 5, 43, 49),
        (472, 53, 0, 36, 45, 72, 303, 3, 46, 56),
        (474, 53, 0, 36, 45, 82, 304, 3, 70, 78),
        (501, 56, 0, 41, 48, 82, 336, 1, 75, 85),
        (503, 56, 0, 41, 48, 81, 337, 1, 73, 83),
        (548, 60, 1, 49, 56, 75, 393, 0, 74, 92),
        (571, 63, 2, 54, 59, 72, 430, 0, 72, 91),
        (605, 64, 2, 56, 60, 69, 465, 0, 58, 78),
    ]
    for vertex in mesh.verts:
        leg_point(vertex, rows)
    return mesh


def shin(faces):
    mesh = section(faces, lambda point: point[0] > 0, 1, 0, 415, (76, 86, 89, 132, 147, 149))
    rows = [
        (76, 38, -24, 20, 27, 82, 97, -5, 52, 59),
        (86, 38, -25, 19, 27, 82, 108, -5, 53, 59),
        (89, 38, -26, 19, 27, 82, 109, -5, 43, 48),
        (132, 42, -29, 21, 27, 81, 140, -6, 44, 49),
        (147, 42, -30, 21, 28, 81, 154, -6, 46, 50),
        (149, 42, -30, 21, 28, 81, 155, -6, 39, 42),
        (230, 46, -34, 32, 38, 80, 184, -7, 42, 46),
        (320, 48, -26, 31, 40, 78, 215, 1, 42, 46),
        (380, 47, -11, 30, 38, 75, 242, 9, 40, 46),
        (415, 48, -5, 30, 40, 74, 273, 9, 31, 36),
    ]
    sole = [
        (-60, 34, 9, 40, -92, 75),
        (-45, 35, 7, 77, -56, 99),
        (-25, 38, 5, 78, -6, 100),
        (0, 38, 9, 78, 52, 100),
        (16, 41, 6, 58, 72, 96),
        (32, 40, 4, 39, 91, 89),
        (60, 40, 7, 29, 116, 76),
        (80, 40, 9, 24, 134, 62),
        (98, 36, 12, 19, 149, 38),
    ]
    for vertex in mesh.verts:
        east, level, depth = vertex.co
        if level >= 76:
            leg_point(vertex, rows)
        else:
            center, bottom, top, forward, height = profile(sole, depth)
            fraction = max(0, min(1, (level - bottom) / (top - bottom)))
            vertex.co = (82 + 2.28 * (east - center), height * fraction, forward * 0.88)
    return mesh


def shapes(faces, detailed):
    limits = (640, 570, 234, 376) if detailed else (130, 86, 62, 92)
    for sculpt, joint, limit in zip((torso, arm, thigh, shin), (0, 2, 4, 8), limits):
        triangles = simplify(sculpt(faces), limit)
        if joint == 8:
            floor = min(point.y for triangle in triangles for point in triangle)
            for triangle in triangles:
                for point in triangle:
                    point.y -= floor
        print(sculpt.__name__, len(triangles), "triangles")
        for triangle in triangles:
            yield joint, triangle
            if joint:
                yield joint + 1, tuple(Vector((-point.x, point.y, point.z)) for point in reversed(triangle))


def clamp(value, least, greatest):
    return max(least, min(value, greatest))


def bib_uv(east, row, rear):
    rows = [
        (498, 340, 976, 21), (509, 340, 976, 23), (520, 339, 976, 74),
        (540, 339, 976, 92), (600, 339, 977, 94), (650, 337, 977, 95),
        (690, 336, 977, 101), (730, 336, 977, 103),
        (765, 335, 978, 108), (810, 334, 979, 117), (835, 333, 979, 120),
    ]
    front, back, half = profile(rows, row)
    center = back if rear else front
    return center + clamp(east * PIXELS_PER_MM, -half, half), max(498, row)


def arm_uv(point, side, rear):
    across = 0.82 * (abs(point.x) - 164) + 0.572 * (point.y - 590)
    distance = 0.572 * (abs(point.x) - 164) - 0.82 * (point.y - 590)
    rows = [
        (-135, 235, 436, 870, 1077, 559, 0.09, 0),
        (-93, 228, 445, 864, 1088, 574, 0.23, -4),
        (-53, 214, 459, 851, 1103, 600, 0.47, -4),
        (-24, 199, 472, 837, 1116, 620, 0.49, -4),
        (-16, 196, 475, 834, 1119, 629, 0.50, -4),
        (0, 188, 482, 827, 1127, 642, 0.53, -4),
        (5, 185, 485, 824, 1130, 650, 0.45, -7),
        (32, 173, 498, 812, 1143, 678, 0.51, -10),
        (65, 153, 519, 792, 1164, 700, 0.49, -14),
        (112, 133, 538, 772, 1185, 722, 0.43, -14),
        (153, 115, 553, 751, 1199, 741, 0.32, -13),
        (200, 96, 574, 736, 1221, 760, 0.10, -4),
    ]
    left, right, back_left, back_right, down, scale, bias = profile(rows, distance)
    if rear:
        left, right = back_left, back_right
    offset = clamp(across, -51, 51) * scale + bias
    return (right if side > 0 else left) + side * 0.82 * offset, down - 0.572 * offset


def leg_uv(east, row, side, rear):
    rows = [
        (750, 70, 267, 400, 910, 1043, 45),
        (810, 74, 264, 404, 906, 1048, 48),
        (850, 77, 263, 404, 905, 1050, 49),
        (875, 77, 263, 404, 906, 1049, 51),
        (892, 77, 264, 401, 909, 1046, 36),
        (900, 73, 273, 392, 917, 1036, 30),
        (947, 75, 271, 393, 916, 1037, 27),
        (990, 80, 261, 400, 909, 1047, 30),
        (1030, 81, 259, 400, 908, 1048, 25),
        (1070, 82, 260, 400, 909, 1048, 26),
        (1110, 82, 257, 398, 906, 1049, 42),
        (1145, 82, 256, 400, 904, 1051, 52),
        (1165, 82, 257, 401, 903, 1051, 46),
    ]
    axis, left, right, back_left, back_right, half = profile(rows, row)
    if rear:
        left, right = back_left, back_right
    offset = clamp((abs(east) - axis) * PIXELS_PER_MM, -half, half)
    return (right if side > 0 else left) + side * offset, min(1164, row)


def uv(point, joint, rear):
    east = -point.x if rear else point.x
    down = SOLE_ROW - point.y * PIXELS_PER_MM
    side = 1 if (joint % 2 == 0) != rear else -1
    if joint == 0:
        column, row = bib_uv(east, down, rear)
    elif joint in (2, 3):
        column, row = arm_uv(point, side, rear)
    else:
        column, row = leg_uv(east, down, side, rear)
    return (column + 0.5) / 1312, (row + 0.5) / 1199


def export(faces, destination, detailed):
    payload = bytearray()
    for joint, triangle in shapes(faces, detailed):
        first, second, third = triangle
        rear = (second - first).cross(third - first).z < 0
        for point in triangle:
            texel = uv(point, joint, rear)
            payload.extend(VERTEX.pack(*(point * 0.001), *texel, joint))
    triangles = len(payload) // (3 * VERTEX.size)
    if triangles > (3000 if detailed else 610):
        raise ValueError(f"Triangle budget exceeded for {destination}")
    print(destination.name, triangles, "triangles")
    destination.write_bytes(payload)


def main():
    source, output = map(Path, sys.argv[sys.argv.index("--") + 1:])
    faces = read_body(source)
    with Path(__file__).with_name("minnow.png").open("rb") as sheet:
        if unpack_from(">2I", sheet.read(24), 16) != (1312, 1199):
            raise ValueError("Expected the 1312 × 1199 Minnow turnaround")
    output.mkdir(parents=True, exist_ok=True)
    export(faces, output / "minnow-lite.body", False)
    export(faces, output / "minnow-hd.body", True)
    (output / "minnow-joints.json").write_text(json.dumps(JOINTS, indent=2) + "\n")


if __name__ == "__main__":
    main()
