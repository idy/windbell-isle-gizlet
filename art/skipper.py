"""Blender 4.5: blender -b --factory-startup --python-exit-code 1 -P art/skipper.py -- avatar.vrm assets/paint/skipper.png .

Retarget the CC0 VRoid Project base to Minnow's mother. The last argument
is the output checkout. Measurements are in millimetres until export.
"""

from math import cos, sin, tau
from pathlib import Path
from struct import pack
import sys

import bmesh
import bpy
from mathutils import Vector

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from minnow_body import VERTEX, clamp, leg_point, profile, read_body, rounded, section, simplify
from retarget import Face


SHEET = (1122, 1402)
PIVOTS = [
    (0, 0, 0), (0, 1420, 0), (162, 1315, 0), (-162, 1315, 0),
    (99, 875, 0), (-99, 875, 0), (0, 1311, 141), (0, 1060, 110),
    (114, 553, 12), (-114, 553, 12), (235, 1096, 0), (-235, 1096, 0),
    (0, 1110, 0), (0, 880, 0), (0, 1260, 146),
]


def jacket(faces):
    body = section(faces, lambda point: point[1] < 910 or abs(point[0]) < 145,
                   1, 631, 1080, (645, 737, 746, 768, 771), shoulders=True)
    rows = [
        (631, 120, 0, 64, 824, 206, 144, 0),
        (645, 120, 0, 64, 850, 206, 143, 0),
        (690, 110, 4, 72, 944, 171, 128, 0),
        (737, 95, 21, 66, 1032, 130, 105, 0),
        (746, 90, 25, 66, 1037, 134, 110, 0),
        (768, 83, 33, 62, 1081, 129, 104, 0),
        (771, 82, 34, 61, 1086, 123, 99, 0),
        (810, 74, 37, 58, 1120, 125, 104, 3),
        (850, 75, 36, 58, 1160, 143, 119, 8),
        (910, 86, 27, 70, 1205, 155, 136, 11),
        (950, 90, 13, 62, 1254, 156, 122, 9),
        (985, 94, 4, 52, 1314, 160, 102, 0),
        (1010, 94, 0, 42, 1344, 142, 85, -3),
        (1020, 82, -8, 30, 1359, 115, 74, -4),
        (1030, 44, -9, 26, 1384, 71, 58, -5),
        (1040, 30, -7, 26, 1398, 54, 49, -4),
        (1054, 27, -5, 27, 1420, 50, 48, 0),
        (1080, 31, -6, 31, 1490, 57, 54, 0),
    ]
    for vertex in body.verts:
        east, level, depth = vertex.co
        radius, center, span, height, width, thick, forward = profile(rows, level)
        side, front = rounded(east / radius, (depth - center) / span, 0.93)
        hem = 16 * side ** 2 * clamp((950 - height) / 126, 0, 1)
        vertex.co = (side * width, height + hem, front * thick + forward)
    for iteration in range(3):
        bmesh.ops.smooth_vert(body, verts=[vertex for vertex in body.verts if 1270 < vertex.co.y < 1395],
                              factor=0.45, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    return body


def sleeve(faces):
    arm = section(faces, lambda point: point[1] > 915, 0, 93, 535, (230, 248, 250, 282, 284, 380))
    rows = [
        (93, 987, -2, -24, 0, 1.40),
        (110, 987, -2, 0, 0, 2.12),
        (140, 986, -2, 58, 0, 2.08),
        (179, 986, -1, 131, -3, 2.19),
        (210, 988, -1, 193, -5, 2.70),
        (230, 987, -3, 219, -6, 3.03),
        (248, 987, -4, 251, -4, 2.52),
        (250, 987, -4, 254, -4, 3.14),
        (282, 987, -2, 328, 0, 2.75),
        (284, 987, -2, 330, 0, 1.67),
        (330, 988, 1, 375, 7, 1.55),
        (380, 988, 7, 429, 17, 1.48),
        (401, 987, 9, 451, 27, 1.56),
        (430, 985, 12, 491, 35, 1.39),
        (460, 986, 16, 532, 43, 1.22),
        (530, 989, 16, 618, 57, 1.14),
    ]
    for vertex in arm.verts:
        along, upper, forward = vertex.co
        center, axis, reach, depth, scale = profile(rows, along)
        twist = -0.95 * clamp((along - 285) / 136, 0, 1)
        upper = (upper - center) * (1 + 0.38 * clamp((along - 404) / 65, 0, 1))
        forward -= axis + max(0, forward - 43) * 0.35
        across = scale * (upper * cos(twist) + forward * sin(twist))
        front = scale * (forward * cos(twist) - upper * sin(twist))
        vertex.co = (162 + 0.35 * reach + 0.937 * across, 1315 - 0.937 * reach + 0.35 * across, depth + front)
    return arm


def trousers(faces):
    leg = section(faces, lambda point: point[0] > 0, 1, 336, 605, (391, 412, 429))
    rows = [
        (336, 48, -20, 30, 36, 116, 497, 10, 56, 62),
        (380, 47, -11, 30, 38, 114, 553, 12, 76, 81),
        (391, 47, -9, 31, 39, 112, 578, 12, 80, 88),
        (412, 48, -5, 30, 40, 110, 622, 10, 73, 82),
        (429, 49, -3, 33, 41, 108, 651, 8, 76, 87),
        (472, 53, 0, 36, 45, 105, 708, 5, 87, 97),
        (500, 56, 0, 41, 48, 100, 760, 0, 95, 104),
        (548, 60, 1, 49, 56, 96, 823, 0, 97, 115),
        (571, 63, 2, 54, 59, 91, 875, 0, 93, 107),
        (605, 64, 2, 56, 60, 86, 933, 0, 76, 93),
    ]
    for vertex in leg.verts:
        leg_point(vertex, rows)
    return leg


def boot(faces):
    leg = section(faces, lambda point: point[0] > 0, 1, 12, 421,
                  (17, 18, 21, 25, 32, 42, 76, 82, 102, 107, 174, 177, 216, 219, 290))
    rows = [
        (12, 40, 20, 29, 75, 138, 0, 63, 79, 155),
        (17, 40, 20, 29, 77, 138, 34, 63, 81, 158),
        (18, 40, 19, 29, 77, 138, 39, 62, 77, 154),
        (21, 40, 16, 27, 74, 138, 62, 60, 75, 148),
        (25, 39, 7, 27, 66, 136, 83, 44, 71, 129),
        (32, 38, -6, 24, 51, 132, 99, 13, 65, 99),
        (42, 38, -13, 20, 43, 130, 115, -2, 60, 82),
        (55, 39, -18, 22, 36, 129, 128, -6, 57, 75),
        (76, 38, -24, 20, 27, 129, 144, -7, 57, 73),
        (82, 38, -25, 20, 27, 129, 168, -7, 61, 71),
        (102, 39, -26, 20, 27, 128, 215, -7, 63, 72),
        (107, 39, -26, 20, 27, 128, 219, -7, 58, 69),
        (174, 44, -31, 25, 31, 126, 301, -9, 66, 78),
        (177, 44, -31, 25, 31, 126, 306, -9, 79, 88),
        (216, 45, -33, 31, 36, 125, 389, -10, 80, 89),
        (219, 45, -33, 31, 36, 125, 392, -10, 65, 72),
        (250, 46, -34, 33, 38, 124, 417, -9, 79, 85),
        (290, 48, -31, 32, 39, 122, 463, -4, 83, 92),
        (330, 48, -22, 31, 39, 119, 506, 4, 78, 86),
        (380, 47, -11, 30, 38, 114, 553, 12, 74, 79),
        (421, 49, -4, 32, 41, 110, 607, 11, 59, 63),
    ]
    for vertex in leg.verts:
        leg_point(vertex, rows)
        if vertex.co.y < 115:
            vertex.co.x += 0.058 * (vertex.co.z - 63) * min(1, (115 - vertex.co.y) / 35)
    return leg


def clothing_uv(point, joint, rear):
    center = 850 if rear else 271
    positive = point.x >= 0 if joint == 0 else joint % 2 == 0
    side = 1 if positive != rear else -1
    row = 1390 - point.y / 1.29
    if joint == 0:
        rows = [
            (278, 22), (303, 25), (321, 69), (346, 109), (374, 125), (410, 107),
            (470, 100), (509, 83), (546, 80), (572, 84), (594, 94), (626, 114),
            (675, 132), (713, 144), (735, 152), (758, 149),
        ]
        row = clamp(row, 305 if rear else 302, 751)
        if rear and row > 365:
            row = max(row, min(448, 365 + (row - 365) * 1.9))
        width, = profile(rows, row)
        lateral = min(width, abs(point.x) * 0.738)
        return center + side * lateral, row - 15 * (lateral / 152) ** 2 * clamp((row - 690) / 50, 0, 1)
    if joint in (2, 3):
        reach = 0.35 * (abs(point.x) - 162) + 0.937 * (1315 - point.y)
        across = 0.937 * (abs(point.x) - 162) + 0.35 * (point.y - 1315)
        rows = [
            (-35, 114, 380, 10), (0, 116, 398, 18), (60, 130, 433, 19),
            (130, 135, 472, 24), (190, 149, 503, 31), (218, 154, 520, 34),
            (250, 165, 542, 34), (256, 166, 547, 38), (324, 177, 582, 39),
            (331, 190, 606, 9), (375, 205, 633, 10), (430, 222, 666, 8),
            (450, 224, 679, 9), (491, 229, 700, 12), (535, 240, 714, 10),
            (582, 246, 720, 6), (620, 248, 725, 3),
        ]
        offset, row, width = profile(rows, reach)
        lateral = clamp(0.68 * across, -width, width)
        return center + side * (offset + lateral * 0.91), row - lateral * 0.42
    rows = [
        (771, 99, 75, 64), (830, 99, 76, 64), (894, 106, 79, 52),
        (930, 110, 82, 49), (965, 114, 84, 44), (995, 119, 90, 48),
        (1040, 124, 96, 56), (1080, 125, 94, 43), (1096, 125, 95, 53),
        (1146, 126, 95, 47), (1154, 126, 96, 39), (1160, 127, 95, 37), (1207, 128, 98, 34),
        (1241, 129, 99, 38), (1265, 129, 98, 34), (1304, 135, 101, 34),
        (1337, 141, 106, 47), (1378, 141, 106, 51),
    ]
    row = clamp(row, 771, 1377)
    axis, offset, width = profile(rows, row)
    lateral = clamp((abs(point.x) - axis) * 0.65, -width, width)
    return center + side * (offset + lateral), row


def cheek(samples, lateral, forward):
    distance = abs(lateral) * samples[-1][0]
    depth, = profile(samples, distance)
    ratio = (depth - samples[-1][1]) / (samples[0][1] - samples[-1][1])
    return forward + (ratio - forward) * min(0.68, forward * 1.2)


class Skipper:
    def __init__(self, detailed):
        self.detailed = detailed
        self.vertices = []

    def triangle(self, corners):
        for point, texel in corners:
            column, row = texel
            self.vertices.append((*(value / 1000 for value in point),
                                  (column + 0.5) / SHEET[0], (row + 0.5) / SHEET[1], self.joint))

    def body(self, faces):
        available = (4400 if self.detailed else 1300) - len(self.vertices) // 3
        targets = (0.17, 0.206, 0.072, 0.137) if self.detailed else (0.18, 0.196, 0.073, 0.141)
        for sculpt, joint, share in zip((jacket, sleeve, trousers, boot), (0, 2, 4, 8), targets):
            triangles = simplify(sculpt(faces), int(available * share))
            print(sculpt.__name__, len(triangles))
            for triangle in triangles:
                if joint == 8:
                    for point in triangle:
                        if point.y < 4:
                            point.y = 0
                first, second, third = triangle
                normal = (second - first).cross(third - first)
                if normal.length < 0.001:
                    continue
                rear = normal.z < 0
                self.joint = joint
                self.triangle([(point, clothing_uv(point, joint, rear)) for point in triangle])
                if joint:
                    self.joint = joint + 1
                    mirror = [Vector((-point.x, point.y, point.z)) for point in reversed(triangle)]
                    self.triangle([(point, clothing_uv(point, joint + 1, rear)) for point in mirror])

    def loft(self, rows, counts, contours=None, drape=False):
        count = counts[1 if self.detailed else 0]
        rings = []
        for band, row in enumerate(rows):
            east, level, front, width, thick, column, down, span, *back = row
            ring = []
            for step in range(count):
                phase = tau * step / count
                lateral, forward = cos(phase), sin(phase)
                if contours and band in contours and 0 < step < count // 2:
                    forward = cheek(contours[band], lateral, forward)
                    bridge = max(0,1-abs(level-1525)/70)*max(0,1-abs(lateral)*3.8)
                    apple = max(0,1-abs(level-1510)/58)*max(0,1-abs(abs(lateral)-0.52)*2.75)
                    lips = max(0,1-abs(level-1481)/27)*max(0,1-abs(lateral)*3.1)
                    sockets = max(0,1-abs(level-1566)/34)*max(0,1-abs(abs(lateral)-0.43)*3.1)
                    forward += (18*bridge+14*apple+7*lips-5*sockets)/thick
                edge = lateral ** 2
                rise = inset = 0
                if drape:
                    rise = edge * (0, 20, 38, 54, 57, 32)[band]
                    rise += min(0, forward) * (0, 5, 14, 31, 32, 0)[band]
                    inset = edge * (0, 3, 17, 43, 43, 0)[band]
                position = (east + width * lateral, level + rise, front + thick * forward)
                texel = column + span * lateral, down - inset
                reverse = (back[0] - back[2] * lateral, back[1] - inset) if back else texel
                ring.append((position, texel, reverse))
            rings.append(ring)
        for upper, lower in zip(rings, rings[1:]):
            for step in range(count):
                following = (step + 1) % count
                texture = 1 if step < count // 2 else 2
                quad = [upper[step], upper[following], lower[following], lower[step]]
                corners = [(corner[0], corner[texture]) for corner in quad]
                if corners[0][0] != corners[1][0]:
                    self.triangle(corners[:3])
                if corners[2][0] != corners[3][0]:
                    self.triangle([corners[0], corners[2], corners[3]])

    def head(self, base):
        self.joint = 1
        skull = [
            (1810, -32, 0, 0, 76, 0, 108, 0, 0),
            (1794, -29, 82, 86, 92, 45, 116, 47, 0),
            (1756, -21, 144, 138, 114, 74, 132, 78, 0),
            (1704, -12, 184, 179, 141, 94, 154, 95, 1210),
            (1663, -8, 193, 190, 162, 94, 173, 96, 1180),
            (1621, -5, 195, 190, 184, 95, 192, 96, 1150),
            (1593, -4, 190, 186, 199, 90, 205, 94, 1137),
            (1566, -2, 174, 179, 213, 83, 216, 85, 1124),
            (1542, 2, 162, 176, 226, 77, 228, 78, 1112),
            (1525, 7, 154, 179, 235, 67, 237, 71, 1106),
            (1501, 16, 124, 157, 248, 53, 247, 61, 1097),
            (1481, 23, 116, 147, 259, 46, 253, 54, 1091),
            (1457, 41, 99, 121, 271, 36, 261, 41, 1080),
            (1438, 67, 65, 84, 282, 25, 267, 24, 0),
            (1421, 100, 0, 0, 292, 0, 273, 0, 0),
        ]
        if not self.detailed:
            skull = [row for index, row in enumerate(skull) if index not in (4, 6, 8, 10)]
        base.face = base.expression("MTH_Fun")
        contours = {index: base.section(row[-1] / 1000) for index, row in enumerate(skull) if row[-1]}
        self.loft([(0, level, front, width, depth, 269, down, span, 850, back, half)
                   for level, front, width, depth, down, span, back, half, altitude in skull],
                  (16, 28), contours)
        self.loft([
            (0, 1930, -94, 0, 0, 271, 12, 0, 850, 12, 0),
            (6, 1915, -94, 68, 58, 274, 27, 37, 850, 26, 38),
            (0, 1874, -88, 116, 90, 273, 44, 60, 850, 46, 58),
            (-7, 1822, -81, 135, 103, 267, 64, 68, 850, 70, 68),
            (-6, 1778, -75, 111, 88, 267, 82, 63, 850, 98, 71),
            (0, 1737, -82, 0, 0, 267, 94, 0, 850, 124, 0),
        ], (8, 16))
        self.locks()
        self.bow()

    def locks(self):
        for side in (-1, 1):
            def lock(rows, sides):
                self.loft([(east * side, level, front, width, depth, 269 + offset * side, down, span)
                           for east, level, front, width, depth, offset, down, span in rows], sides)

            lock([
                (24, 1765, 92, 0, 0, 17, 106, 0),
                (72, 1720, 123, 49, 38, 38, 133, 20),
                (123, 1655, 130, 46, 42, 61, 162, 18),
                (166, 1604, 101, 43, 44, 79, 191, 14),
                (211, 1580, 64, 0, 0, 87, 201, 0),
            ], (4, 10))
            lock([
                (169, 1650, 48, 0, 0, 81, 183, 0),
                (163, 1571, 64, 22, 22, 76, 216, 5),
                (151, 1529, 55, 15, 19, 70, 236, 5),
                (179, 1484, 43, 14, 15, 80, 199, 4),
                (178, 1449, 35, 9, 10, 71, 187, 3),
                (150, 1418, 30, 0, 0, 66, 182, 0),
            ], (4, 8))
            if self.detailed:
                lock([
                    (120, 1736, -51, 0, 0, 60, 136, 0),
                    (166, 1668, -46, 37, 62, 79, 164, 15),
                    (181, 1619, -43, 31, 52, 83, 184, 10),
                    (203, 1602, -28, 22, 33, 86, 195, 6),
                    (227, 1599, -5, 0, 0, 87, 201, 0),
                ], (0, 8))
                lock([
                    (141, 1642, -38, 0, 0, 72, 158, 0),
                    (173, 1586, -28, 32, 42, 82, 184, 10),
                    (199, 1551, -11, 16, 23, 83, 197, 5),
                    (204, 1519, -1, 9, 11, 80, 201, 3),
                    (186, 1494, 6, 0, 0, 80, 195, 0),
                ], (0, 6))
                lock([
                    (147, 1579, 36, 0, 0, 73, 217, 0),
                    (146, 1544, 39, 24, 21, 74, 227, 6),
                    (139, 1516, 42, 17, 16, 73, 238, 5),
                    (135, 1503, 45, 0, 0, 70, 244, 0),
                ], (0, 8))
                self.earring(side)

    def earring(self, side):
        def edge(step, inner):
            angle = tau * step / 10
            radius = 8 if inner else 14
            height = 13 if inner else 20
            return ((side * 139 + radius * cos(angle), 1491 + height * sin(angle), 49),
                    (334 + 5 * cos(angle), 261 - 8 * sin(angle)))

        for step in range(10):
            self.triangle([edge(step, True), edge(step, False), edge(step + 1, False)])
            self.triangle([edge(step, True), edge(step + 1, False), edge(step + 1, True)])

    def bow(self):
        self.loft([
            (143, 1820, -4, 0, 0, 356, 84, 0),
            (131, 1804, 0, 49, 27, 348, 88, 22),
            (142, 1779, 4, 37, 30, 350, 98, 15),
            (169, 1741, 5, 0, 0, 358, 116, 0),
        ], (4, 10))
        self.loft([
            (134, 1787, -12, 0, 0, 347, 101, 0),
            (179, 1736, -22, 22, 13, 373, 134, 8),
            (216, 1694, -47, 26, 11, 397, 155, 8),
            (235, 1653, -63, 0, 0, 405, 176, 0),
        ], (4, 8))
        self.loft([
            (124, 1780, -8, 0, 0, 346, 107, 0),
            (166, 1706, -17, 29, 13, 371, 158, 5),
            (193, 1640, -32, 27, 17, 381, 196, 9),
            (213, 1587, -41, 0, 0, 394, 216, 0),
        ], (4, 8))

    def scarf(self):
        self.joint = 0
        self.loft([
            (0, 1390, 0, 0, 0, 271, 334, 0, 850, 335, 0),
            (0, 1355, 0, 141, 99, 271, 349, 91, 850, 355, 87),
            (0, 1316, 0, 208, 121, 271, 371, 110, 850, 386, 103),
            (0, 1262, 3, 225, 141, 271, 411, 136, 850, 432, 129),
            (0, 1254, 3, 215, 139, 271, 416, 133, 850, 435, 127),
            (0, 1298, 3, 0, 0, 271, 404, 0, 850, 430, 0),
        ], (10, 24), drape=True)
        self.loft([
            (0, 1420, -21, 0, 0, 314, 297, 0, 850, 289, 0),
            (0, 1404, -15, 89, 74, 271, 307, 52, 850, 304, 56),
            (0, 1378, -3, 119, 106, 271, 330, 78, 850, 321, 65),
            (0, 1347, 14, 103, 115, 271, 349, 60, 850, 330, 51),
            (0, 1313, 54, 54, 80, 271, 370, 27, 850, 339, 25),
            (0, 1301, 84, 0, 0, 271, 377, 0, 850, 342, 0),
        ], (8, 16))
        self.loft([
            (0, 1347, 126, 0, 0, 270, 351, 0),
            (0, 1330, 137, 30, 19, 270, 362, 19),
            (0, 1308, 140, 23, 16, 270, 376, 14),
            (0, 1293, 140, 0, 0, 270, 383, 0),
        ], (4, 10))
        for side in (-1, 1):
            self.loft([
                (side * 9, 1318, 129, 0, 0, 270 + side * 6, 379, 0),
                (side * 30, 1276, 150, 25, 13, 270 + side * 25, 409, 16),
                (side * 53, 1222, 151, 31, 14, 270 + side * 45, 448, 17),
                (side * 75, 1172 - 12 * side, 134, 0, 0, 270 + side * 60, 471 + side * 15, 0),
            ], (4, 8))

    def build(self, base, faces, destination):
        self.head(base)
        self.scarf()
        print("Head and scarf", len(self.vertices) // 3)
        self.body(faces)
        if len(self.vertices) > (4400 if self.detailed else 1300) * 3:
            raise ValueError("Triangle budget exceeded")
        payload = bytearray(pack("<I", len(PIVOTS)))
        for pivot in PIVOTS:
            payload.extend(pack("<3f", *(value / 1000 for value in pivot)))
        payload.extend(pack("<I", len(self.vertices)))
        for vertex in self.vertices:
            payload.extend(VERTEX.pack(*vertex))
        print(destination.name, len(self.vertices) // 3, "triangles")
        destination.write_bytes(payload)


def painted_cloth(sheet):
    material = bpy.data.materials.new("Skipper • Painted turnaround")
    material.use_nodes = True
    material.use_backface_culling = False
    graph = material.node_tree
    surface = graph.nodes.get("Principled BSDF")
    surface.inputs["Roughness"].default_value = 0.86
    canvas = graph.nodes.new("ShaderNodeTexImage")
    canvas.location = (-570, 300)
    canvas.image = sheet
    graph.nodes.active = canvas
    graph.links.new(canvas.outputs["Color"], surface.inputs["Base Color"])
    return material


def blender_point(position):
    east, height, forward = position
    return Vector((east, -forward, height))


def rig_mesh(vertices, sheet):
    names = (
        "Root", "Head", "Arm.L", "Arm.R", "Thigh.L", "Thigh.R", "Shell", "Buckle",
        "Shin.L", "Shin.R", "Forearm.L", "Forearm.R", "Chest", "Hips", "Scarf",
    )
    parents = (None, 0, 0, 0, 0, 0, 0, 0, 4, 5, 2, 3, 0, 0, 6)
    tails = [
        (0, 300, 0), (0, 1860, 0), PIVOTS[10], PIVOTS[11],
        PIVOTS[8], PIVOTS[9], PIVOTS[14], (0, 1120, 111),
        (129, 111, -7), (-129, 111, -7), (358, 780, 50), (-358, 780, 50),
        (0, 1315, 0), (0, 1010, 0), (56, 1170, 145),
    ]
    scene = bpy.context.scene
    skeleton = bpy.data.armatures.new("Skipper • Joint pivots")
    rig = bpy.data.objects.new("Skipper", skeleton)
    scene.collection.objects.link(rig)
    scene.view_layers[0].objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    bones = []
    for index, name in enumerate(names):
        bone = skeleton.edit_bones.new(name)
        bone.head = blender_point(PIVOTS[index]) / 1000
        bone.tail = blender_point(tails[index]) / 1000
        if parents[index] is not None:
            bone.parent = bones[parents[index]]
        bones.append(bone)
    bpy.ops.object.mode_set(mode="OBJECT")
    skeleton.display_type = "STICK"
    rig.show_in_front = True
    indices = {}
    grouped = [[] for name in names]
    corners = []
    for vertex in vertices:
        joint = vertex[5]
        key = (vertex[:3], joint)
        if key not in indices:
            grouped[joint].append(len(indices))
            indices[key] = len(indices)
        corners.append(indices[key])
    mesh = bpy.data.meshes.new("Skipper • HD triangles")
    positions = [blender_point(point) for point, joint in indices]
    mesh.from_pydata(positions, [], list(zip(corners[::3], corners[1::3], corners[2::3])), shade_flat=False)
    if mesh.validate():
        raise ValueError("Could not preserve the in-game triangles")
    atlas = mesh.uv_layers.new(name="Turnaround")
    for corner, vertex in zip(atlas.uv, vertices):
        corner.vector = (vertex[3], 1 - vertex[4])
    mesh.materials.append(painted_cloth(sheet))
    mesh.update()
    actor = bpy.data.objects.new("Minnow's mother", mesh)
    scene.collection.objects.link(actor)
    actor.parent = rig
    for name, members in zip(names, grouped):
        group = actor.vertex_groups.new(name=name)
        if members:
            group.add(members, 1, "REPLACE")
    actor.modifiers.new("Rigid joints", "ARMATURE").object = rig


def save_scene(art):
    scene = bpy.context.scene
    scene.name = "Windbell Isle • Skipper"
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
            view = space.region_3d
            view.view_perspective = "ORTHO"
            view.view_location = (0, 0, 0.965)
            view.view_distance = 2.7
            view.view_rotation = (2 ** -0.5, 2 ** -0.5, 0, 0)
    bpy.ops.wm.save_as_mainfile(filepath=str(art / "skipper.blend"), compress=True, relative_remap=False)
    bpy.ops.export_scene.gltf(filepath=str(art / "skipper.glb"), export_format="GLB",
                              export_yup=True, export_animations=False, export_skins=True)


def main():
    if not bpy.app.background:
        raise RuntimeError("Build the skipper in Blender background mode")
    source, texture, root = [Path(path).resolve() for path in sys.argv[sys.argv.index("--") + 1:]]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    sheet = bpy.data.images.load(str(texture))
    if tuple(sheet.size) != SHEET:
        raise ValueError(f"Expected a {SHEET[0]} by {SHEET[1]} skipper turnaround")
    sheet.pack()
    sheet.filepath_raw = "//../assets/paint/skipper.png"
    art = root / "art"
    models = root / "assets" / "models"
    art.mkdir(parents=True, exist_ok=True)
    models.mkdir(parents=True, exist_ok=True)
    faces = read_body(source)
    Skipper(False).build(Face(source), faces, models / "skipper.mesh")
    detailed = Skipper(True)
    detailed.build(Face(source), faces, models / "skipper-hd.mesh")
    rig_mesh(detailed.vertices, sheet)
    save_scene(art)


if __name__ == "__main__":
    main()
