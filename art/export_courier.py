"""Run with Blender 4.5 using blender -b --factory-startup --python-exit-code 1 -P art/export_courier.py"""

from collections import Counter, defaultdict
from ctypes import c_float
from math import floor, isfinite, radians
from pathlib import Path
from struct import Struct

import bpy
from mathutils import Euler, Matrix, Quaternion, Vector


ART = Path(__file__).resolve().parent
ASSETS = ART.parent / "assets"
COUNT = Struct("<I")
PIVOT = Struct("<3f")
VERTEX = Struct("<5fB")
AXES = Matrix(((1, 0, 0), (0, 0, -1), (0, 1, 0)))
JOINTS = (
    "Root", "Head", "Shoulder.L", "Shoulder.R", "Thigh.L", "Thigh.R",
    "Scarf", "Wind vial", "Shin.L", "Shin.R",
    "Forearm.L", "Forearm.R", "Chest", "Hips", "Scarf end",
)
NAMES = tuple(f"{index:02}  {title}" for index, title in enumerate(JOINTS))
PARENTS = (None, 12, 12, 12, 13, 13, 12, 13, 4, 5, 2, 3, 0, 0, 6)
EXTRA_PIVOTS = (
    (0.258, 0.68, 0.027), (-0.258, 0.68, 0.027), (0, 0.60, 0),
    (0, 0.50, 0), (0.19, 0.87, -0.12),
)


def read_mesh(path):
    data = path.read_bytes()
    header = COUNT.size + PIVOT.size * len(JOINTS)
    if len(data) < header + COUNT.size or COUNT.unpack_from(data)[0] != len(JOINTS):
        raise ValueError(f"{path} requires {len(JOINTS)} joint pivots")
    pivots = [Vector(point) for point in PIVOT.iter_unpack(data[COUNT.size:header])]
    pivots[10:] = map(Vector, EXTRA_PIVOTS)
    if not all(isfinite(value) for point in pivots for value in point):
        raise ValueError(f"Invalid pivot in {path}")
    count, = COUNT.unpack_from(data, header)
    payload = data[header + COUNT.size:]
    if not count or count % 3 or len(payload) != count * VERTEX.size:
        raise ValueError(f"Invalid triangle stream in {path} for {count} vertices")
    vertices = list(VERTEX.iter_unpack(payload))
    for index, vertex in enumerate(vertices):
        if (not all(map(isfinite, vertex[:3])) or not 0 <= vertex[3] <= 1
                or not 0 <= vertex[4] <= 1 or vertex[5] >= len(JOINTS)):
            raise ValueError(f"Invalid vertex {index} in {path}")
    return pivots, vertices


def f32(value):
    return c_float(value).value


def ramp(value, start, span):
    ratio = f32(f32(value - f32(start)) / f32(span))
    return max(0.0, min(1.0, ratio))


def influences(point, joint):
    """Match Shape::courier's f32 arithmetic and unsigned byte rounding."""
    def blend(low, high):
        return ramp(point.y, low, f32(high) - f32(low))

    if joint == 0 and point.y > f32(0.58):
        primary, second, weight = 0, 12, blend(0.58, 0.76)
    elif joint == 0:
        primary, second, weight = 13, 0, blend(0.49, 0.58)
    elif joint in (2, 3):
        primary, second, weight = joint, joint + 8, 1 - blend(0.626, 0.72)
    elif joint in (4, 5) and point.y > f32(0.45):
        primary, second, weight = joint, 13, blend(0.45, 0.551)
    elif joint in (4, 5, 8, 9):
        thigh = joint if joint < 8 else joint - 4
        primary, second, weight = thigh, thigh + 4, 1 - blend(0.286, 0.372)
    elif joint == 6:
        primary, second, weight = 6, 14, ramp(point.x, 0.19, 0.127)
    else:
        return ((joint, 255),)
    share = floor(f32(f32(weight) * 255) + 0.5)
    return ((primary, 255 - share), (second, share))


def painted_material():
    image = bpy.data.images.load(str(ASSETS / "paint" / "courier.png"))
    image.colorspace_settings.name = "sRGB"
    image.pack()
    image.filepath_raw = "//../assets/paint/courier.png"
    material = bpy.data.materials.new("Courier • Painted cloth")
    material.use_nodes = True
    material.use_backface_culling = False
    graph = material.node_tree
    surface = graph.nodes.get("Principled BSDF")
    surface.inputs["Roughness"].default_value = 0.82
    texture = graph.nodes.new("ShaderNodeTexImage")
    texture.location = (-550, 300)
    texture.image = image
    graph.nodes.active = texture
    graph.links.new(texture.outputs["Color"], surface.inputs["Base Color"])
    return material


def build_mesh(vertices):
    points = []
    indices = {}
    triangles = []
    copies = Counter()
    bindings = [[] for name in NAMES]
    for start in range(0, len(vertices), 3):
        corners = [(row[:3], row[5]) for row in vertices[start:start + 3]]
        face = tuple(sorted(corners))
        triangle = []
        for position, joint in corners:
            key = position, joint, copies[face]
            if key not in indices:
                indices[key] = len(points)
                bindings[joint].append(len(points))
                points.append(Vector(position))
            triangle.append(indices[key])
        copies[face] += 1
        triangles.append(triangle)

    mesh = bpy.data.meshes.new("Courier • Painted triangles")
    mesh.from_pydata([AXES @ point for point in points], [], triangles, shade_flat=False)
    if mesh.validate():
        raise ValueError("Blender could not preserve the original triangles")
    atlas = mesh.uv_layers.new(name="Atlas")
    for corner, vertex in zip(atlas.uv, vertices):
        corner.vector = (vertex[3], 1 - vertex[4])
    mesh.materials.append(painted_material())
    mesh.update()

    courier = bpy.data.objects.new("Courier", mesh)
    bpy.context.scene.collection.objects.link(courier)
    groups = [courier.vertex_groups.new(name=name) for name in NAMES]
    batches = defaultdict(list)
    for source, members in enumerate(bindings):
        for index in members:
            for joint, share in influences(points[index], source):
                if share:
                    batches[joint, share].append(index)
    for (joint, share), members in batches.items():
        groups[joint].add(members, share / 255, "REPLACE")
    parts = [[points[index] for index in members] for members in bindings]
    return courier, parts


def palm_center(shoulder, arm):
    fingertip = min(point.y for point in arm)
    hand = [point for point in arm if point.y <= fingertip + (shoulder.y - fingertip) * 0.18]
    return sum(hand, Vector()) / len(hand)


def build_rig(pivots, parts, height):
    armature = bpy.data.armatures.new("Windbell Isle • Courier")
    rig = bpy.data.objects.new("Courier • Controls", armature)
    bpy.context.scene.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    rig.select_set(True)
    rig.show_in_front = True
    armature.display_type = "STICK"
    bpy.ops.object.mode_set(mode="EDIT")
    controls = [armature.edit_bones.new(name) for name in NAMES]
    ends = {0: 13, 2: 10, 3: 11, 4: 8, 5: 9, 6: 14, 12: 1, 13: 12}
    for index, pivot in enumerate(pivots):
        if index in ends:
            tail = pivots[ends[index]]
        elif index in (10, 11):
            tail = palm_center(pivots[index - 8], parts[index - 8])
        elif index == 14:
            tail = max(parts[6], key=lambda point: (point - pivots[6]).length_squared)
        elif index == 1:
            crown = max(point.y for point in parts[index])
            tail = Vector((pivot.x, pivot.y + (crown - pivot.y) * 0.72, pivot.z))
        elif index in (8, 9):
            sole = min(point.y for point in parts[index])
            tail = Vector((pivot.x, sole + (pivot.y - sole) * 0.15, pivot.z))
        else:
            tail = pivot + Vector((0, -0.065 * height, 0))
        controls[index].head = AXES @ pivot
        controls[index].tail = AXES @ tail
    for index, parent in enumerate(PARENTS):
        if parent is not None:
            controls[index].parent = controls[parent]
            controls[index].use_connect = ends.get(parent) == index
    bpy.ops.object.mode_set(mode="OBJECT")
    for index, name in enumerate(NAMES):
        bone = armature.bones[name]
        bone["mesh_id"] = index
        if name.endswith(".L"):
            bone.color.palette = "THEME03"
        elif name.endswith(".R"):
            bone.color.palette = "THEME02"
    return rig


def rotation(angles):
    if isinstance(angles, Quaternion):
        return angles
    if isinstance(angles, (int, float)):
        angles = (angles, 0, 0)
    return Euler(tuple(map(radians, angles)), "XYZ").to_quaternion()


def listen(key, pivots, parts, height):
    shoulder = pivots[2]
    upper = pivots[10] - shoulder
    lower = palm_center(shoulder, parts[2]) - pivots[10]
    top = max(point.y for point in parts[7])
    length = top - min(point.y for point in parts[7])
    stopper = [point for point in parts[7] if point.y >= top - 0.25 * length]
    neck = sum(stopper, Vector()) / len(stopper) - pivots[7]
    grip = height * Vector((-0.02, 0.009, 0.006))
    fold = rotation((-22, -10, -5))
    grasp = (upper + fold @ lower).rotation_difference(pivots[7] + neck - shoulder - grip)
    raised = rotation((-81, 15, -6))
    key(1, {})
    for frame, reach, trail in [(5, 0, 0), (9, 0.22, -0.4), (13, 0.56, -0.9), (17, 0.86, -0.5),
                                (22, 1, 0.6), (32, 0.97, -0.3), (43, 1, 0.25), (47, 0.8, 0.8),
                                (51, 0.38, 0.4), (54, 0.1, -0.4), (56, 0, -0.3)]:
        chest = rotation((-3 * reach, 5 * reach, -3 * reach))
        hips = rotation((0, -4 * reach, 0))
        arm = grasp.slerp(raised, reach)
        elbow = fold.slerp(rotation((-66, -6, 0)), reach)
        palm = shoulder + arm @ (upper + elbow @ lower)
        hand = pivots[12] + chest @ (palm - pivots[12])
        target = pivots[13] + hips.conjugated() @ (hand + grip - pivots[13])
        tilt = rotation((4 * reach + 6 * trail, 14 * reach, -8 * reach))
        key(frame, {1: (5 * reach, 17 * reach, -9 * reach), 2: arm, 10: elbow,
                    3: (5 * reach, 0, -4 * reach), 11: (-28 * reach, 8 * reach, 6 * reach),
                    6: (6 * reach, -4 * reach, 0), 14: (12 * trail, 5 * reach, 6 * trail),
                    7: tilt, 12: chest, 13: hips}, bottle=target - tilt @ neck - pivots[7])
    key(60, {})


def animate(rig, pivots, parts, height):
    scene = bpy.context.scene
    scene.render.fps = 24
    storage = rig.animation_data_create()
    controls = [rig.pose.bones[name] for name in NAMES]
    bases = [(control.bone.matrix_local.to_3x3().transposed() @ AXES).to_quaternion()
             for control in controls]

    def action(title):
        clip = bpy.data.actions.new(title)
        clip.use_fake_user = True
        storage.action = clip
        return clip

    def key(frame, angles, lift=0, bottle=None, breath=0):
        shifts = {0: Vector((0, lift, 0)), 7: bottle or Vector(), 12: Vector((0, height * 0.005 * breath, 0))}
        for index, control in enumerate(controls):
            basis = bases[index]
            local = basis @ rotation(angles.get(index, 0)) @ basis.conjugated()
            if frame > 1:
                local.make_compatible(control.rotation_quaternion)
            control.rotation_quaternion = local
            control.keyframe_insert("rotation_quaternion", frame=frame, group=control.name)
            if index in shifts:
                control.location = basis @ shifts[index]
                control.keyframe_insert("location", frame=frame, group=control.name)

    def plant_feet(start, end):
        root = controls[0]
        for frame in range(start, end + 1):
            scene.frame_set(frame)
            soles = []
            for index in (8, 9):
                shin = controls[index]
                transform = shin.matrix @ shin.bone.matrix_local.inverted() @ AXES.to_4x4()
                soles.append(min((transform @ point).z for point in parts[index]))
            root.location -= bases[0] @ Vector((0, min(soles), 0))
            root.keyframe_insert("location", frame=frame, group=root.name)

    idle = action("Sea breeze")
    breeze = [
        (1, 0, 0, 0, 0), (13, 0.55, 1, 0.8, -0.4), (25, 1, 0, 0.6, 1),
        (37, 0.7, -1, -1, 0.3), (49, 0, 0, 0, -0.8), (61, -0.7, 1, 1, 0.1),
        (73, -1, 0, 0.1, 0.8), (85, -0.6, -1, -0.6, -0.4), (97, 0, 0, 0, 0),
    ]
    for frame, sway, breath, flutter, trail in breeze:
        key(frame, {1: (-2 * sway, 6 * sway, 2 * sway), 2: (3 * sway, 0, 2 * breath),
                    3: (-3 * sway, 0, -2 * breath), 6: (7 * flutter, 7 * sway, 3 * flutter),
                    7: (5 * sway, 0, 4 * flutter), 10: -7 * abs(sway), 11: -5 * abs(breath),
                    12: (-2 * breath, 3 * sway, 1.5 * sway), 13: (0, -2 * sway, 0),
                    14: (14 * trail, 6 * flutter, 5 * trail)}, breath=breath)

    action("Run")
    stride = [
        (-47, 33, 22, 55, 47, -31, 0.025, 16, -4),
        (-24, 26, 10, 88, 32, -22, 0, 8, 9),
        (-12, 25, -26, 96, 5, 4, 0, 10, -8),
        (10, 21, -52, 61, -23, 34, 0, 18, -12),
    ]
    for step in range(9):
        hip, knee, far_hip, far_knee, arm, far_arm, rise, lift, trail = stride[step % 4]
        if step % 8 >= 4:
            hip, far_hip = far_hip, hip
            knee, far_knee = far_knee, knee
            arm, far_arm = far_arm, arm
        twist = (arm - far_arm) / 78
        key(1 + step * 3, {1: (-11, -6 * twist, 2 * twist), 2: (arm, 0, 5),
                           3: (far_arm, 0, -5), 4: hip, 5: far_hip, 8: knee, 9: far_knee,
                           6: (lift, 15 + 5 * twist, 2 * twist), 7: (8 * twist, 0, 6 + 3 * twist),
                           10: (-48 + 12 * twist, -10, -6), 11: (-48 - 12 * twist, 10, 6),
                           12: (9 - 80 * rise, 10 * twist, -3 * twist),
                           13: (0, -8 * twist, 2 * twist), 14: (trail, 11 * twist, -5 * twist)},
            lift=rise * height)
    plant_feet(4, 10)
    plant_feet(16, 22)

    action("Look up")
    for frame, rise in [(1, 0), (8, 0.12), (18, 1), (38, 0.92), (49, 1)]:
        key(frame, {1: (-15 * rise, 6 * rise, 2 * rise), 2: (-4 * rise, 0, 6 * rise),
                    3: (-7 * rise, 0, -4 * rise), 6: (6 * rise, -5 * rise, 0),
                    10: -14 * rise, 11: -18 * rise, 12: (-5 * rise, 3 * rise, 0),
                    13: (0, -2 * rise, 0), 14: (8 * rise, -6 * rise, 0)})

    action("Joy")
    for frame, cheer in [(1, 0), (7, 1), (13, 0.2), (19, 1), (25, 0)]:
        spread = 9 + 27 * cheer
        key(frame, {1: (-4 * cheer, 4, -4 * cheer), 2: (-10 - 9 * cheer, 0, spread),
                    3: (-10 - 9 * cheer, 0, -spread), 6: (5, 6 * cheer, 7 * cheer),
                    4: -12 * cheer, 5: -12 * cheer, 8: 19 * cheer, 9: 19 * cheer,
                    10: -12 - 19 * cheer, 11: -14 - 20 * cheer,
                    12: (-5 * cheer, -4 * cheer, -2 * cheer), 13: (0, 3 * cheer, 0),
                    14: (-11 * cheer, 7 * cheer, 2)})
    plant_feet(1, 25)

    action("Glide")
    for frame, bank in [(1, 0), (13, 1), (25, 0), (37, -1), (49, 0)]:
        key(frame, {1: (-9, 6 * bank, -2 * bank), 2: (-146, 0, -19), 3: (-146, 0, 19),
                    4: 12 + 7 * bank, 5: 3 - 9 * bank, 8: 30, 9: 21,
                    6: (14 + 5 * bank, 16 + 6 * bank, 6 * bank), 7: (9, -5, 7 * bank),
                    10: -12 - 4 * bank, 11: -12 + 4 * bank,
                    12: (4, -4 * bank, 5 * bank), 13: (0, 3 * bank, -3 * bank),
                    14: (8 - 9 * bank, 12, 9 * bank)})

    action("Land")
    for frame, bend, flutter in [(1, 0.25, 1), (6, 1, 0.7), (11, 0.45, -0.65),
                                 (17, 0.1, -0.2), (23, 0, 0)]:
        key(frame, {1: -6 * bend, 2: (-14 * bend, 0, 17 * bend), 3: (-16 * bend, 0, -16 * bend),
                    4: -39 * bend, 5: -38 * bend, 8: 65 * bend, 9: 65 * bend,
                    6: (15 * flutter, 6 * flutter, 2 * flutter), 7: (-14 * flutter, 0, 6 * bend),
                    10: -36 * bend, 11: -33 * bend, 12: (16 * bend, -4 * bend, 0),
                    13: (-4 * bend, 3 * bend, 0), 14: (21 * (bend - flutter), 9 * flutter, 0)})
    plant_feet(1, 23)

    action("Listen")
    listen(key, pivots, parts, height)

    action("On the pier")
    for frame, sway in [(1, 0), (16, 1), (31, 0), (46, -1), (61, 0)]:
        key(frame, {1: (-11 + 3 * sway, 7 + 4 * sway, 2), 2: (15, 0, 7), 3: (16, 0, -7),
                    4: -90, 5: -90, 8: 91 + 14 * sway, 9: 95 - 14 * sway,
                    6: (5 * sway, 1, 6 * sway), 7: (-12, 0, 9 + 4 * sway),
                    10: -12 + 4 * sway, 11: -12 - 4 * sway,
                    12: (-4, 3 * sway, 2 * sway), 13: (0, -2 * sway, -sway),
                    14: (-7 * sway, 4 * sway, 2)}, breath=sway)

    storage.action = idle
    scene.frame_start, scene.frame_end = map(int, idle.frame_range)
    scene.frame_set(scene.frame_start)


def front_view(center, height):
    scene = bpy.context.scene
    scene.name = "Windbell Isle • Courier"
    scene.view_settings.view_transform = "Standard"
    scene.unit_settings.system = "METRIC"
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.light = "FLAT"
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.shading.color_type = "TEXTURE"
            space.shading.light = "FLAT"
            space.shading.show_backface_culling = False
            view = space.region_3d
            view.view_perspective = "ORTHO"
            view.view_location = center
            view.view_distance = height * 1.45
            view.view_rotation = rotation(90)


def main():
    if not bpy.app.background:
        raise RuntimeError("Run in background mode (-b) to protect the open scene")
    pivots, vertices = read_mesh(ASSETS / "models" / "courier-hd.mesh")
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    courier, parts = build_mesh(vertices)
    height = courier.dimensions.z
    rig = build_rig(pivots, parts, height)
    courier.parent = rig
    courier.modifiers.new("Two-joint skin", "ARMATURE").object = rig
    animate(rig, pivots, parts, height)
    center = sum(map(Vector, courier.bound_box), Vector()) / 8
    front_view(center, height)
    bpy.ops.wm.save_as_mainfile(filepath=str(ART / "courier.blend"), compress=True, relative_remap=False)
    bpy.ops.export_scene.gltf(
        filepath=str(ART / "courier.glb"), export_format="GLB", export_yup=True,
        export_animation_mode="ACTIONS", export_anim_single_armature=True,
        export_force_sampling=True, export_anim_slide_to_zero=True, export_extras=True,
        export_optimize_animation_keep_anim_armature=False,
    )
    print(f"Courier exported with {len(vertices) // 3} triangles and {len(bpy.data.actions)} clips")


if __name__ == "__main__":
    main()
