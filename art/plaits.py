"""Wind Courier hairstyle, in millimetres in the portrait's local coordinates."""

from math import cos, sin, tau

from shared_head import CHILD_CHIN, child_point, child_triangles


def head(actor):
    fine = actor.detailed

    def corner(point, panel, lateral=0.0):
        east, depth, height = point
        if panel in ("face", "neck"):
            # Match the cheek UVs at the jawline. Pull the underside toward
            # the chin texel so it never samples the mouth or nose.
            level = height if panel == "face" else CHILD_CHIN[1] + (height - CHILD_CHIN[1]) * abs(lateral)
            uv = (512 + 5 * east, 512 - 5 * level)
        elif panel == "temple":
            uv = (1792 - 2 * depth, -768 - 2 * (height - 18))
        elif panel == "pin":
            uv = (1792 + 4 * (east - 58), 768 - 4 * (height - 31))
            depth = 124 - 0.75 * east + 0.6 * (depth - 90)
        elif panel == "back":
            uv = (1792 - 2.1 * east, 256 - 2.1 * (height - 21))
        elif panel == "braid":
            uv = (1792 + 2 * east, 768 - 2 * (height + 100))
        else:
            uv = (1280 + 2.1 * east, 256 - 2.1 * (height - 21))
        x, y, z = child_point(east, height, depth)
        return (x, 231 - y, z + 6), uv

    def surface(rows, panel, wrap=False):
        width = len(rows[0])
        for upper, lower in zip(rows, rows[1:]):
            for column in range(width if wrap else width - 1):
                other = (column + 1) % width
                points = [upper[column], upper[other], lower[other], lower[column]]
                view = panel
                if view == "cap":
                    direction = cos((column + 0.5) * tau / width)
                    view = "temple" if abs(direction) < 0.4 else ("back" if direction < 0 else "front")
                actor.facet(1, *(corner(point, view) for point in points))

    for rear, points in child_triangles(fine):
        if min(point[1] for point in points) >= 64:
            continue
        panel = ("back" if points[0][1] > -49 else "neck") if rear else "face"
        actor.facet(1, *(corner((east, depth, up), panel, lateral) for east, up, depth, lateral in points))
    actor.tube(0, [(0, 346, 0, 44, 46, 284, 387, 26), (0, 434, 0, 42, 43, 282, 412, 21)], 8)
    longitudes = 32 if fine else 16
    rows = []
    for step in (
        [0.002, 0.14, 0.25, 0.35, 0.45, 0.55, 0.65, 0.75, 0.84, 0.92, 1.0]
        if fine
        else [0.002, 0.25, 0.46, 0.64, 0.82, 1.0]
    ):
        row = []
        for column in range(longitudes):
            angle = tau * column / longitudes
            fringe = min(1, max(0, (0.83 - cos(angle)) * 2.65))
            stop = 1.30 + 1.17 * fringe + 0.04 * sin(angle * 7)
            arc = stop * step
            row.append((91 * sin(arc) * sin(angle), -9 + 115 * sin(arc) * cos(angle), 13 + 101 * cos(arc)))
        rows.append(row)
    surface(rows, "cap", True)
    for sign in (-1, 1):
        side = []
        for height, radius, depth in [
            (84, 64, 36),
            (48, 88, 60),
            (8, 99, 69),
            (-20, 94, 63),
            (-47, 81, 49),
            (-63, 66, 30),
        ]:
            side.append(
                [
                    (sign * (radius - (0.23 * radius) * t * t), -10 + depth * t, height + 5 * t * t)
                    for t in ([-1, -0.66, -0.33, 0, 0.33, 0.66, 1] if fine else [-1, 0, 1])
                ]
            )
        surface(side, "temple")

    def lock(path, sign=1, side=0):
        sections = []
        for east, depth, height, radius in path:
            strip = []
            for fraction in [-1, -0.5, 0, 0.5, 1] if fine else [-1, 0, 1]:
                offset = radius * fraction
                strip.append(
                    (
                        sign * (east + offset * cos(side)),
                        depth - offset * sin(side) + radius * 0.45 * (1 - fraction * fraction),
                        height,
                    )
                )
            sections.append(strip)
        surface(sections, "front")

    lock([(-9, 44, 101, 5), (-17, 90, 68, 19), (-14, 100, 35, 14), (-6, 94, 10, 9), (11, 83, -10, 0.4)])
    lock([(-18, 27, 107, 4), (-28, 83, 73, 18), (-37, 88, 43, 16), (-53, 77, 15, 8), (-65, 65, 4, 0.3)])
    lock([(-1, 28, 108, 5), (21, 79, 79, 20), (26, 95, 49, 17), (42, 82, 19, 9), (60, 64, 4, 0.4)])
    lock([(8, 25, 106, 4), (1, 90, 65, 20), (8, 97, 29, 14), (5, 88, 6, 6), (1, 85, -1, 0.2)])
    for sign in [-1, 1]:
        lock(
            [(32, 54, 88, 5), (56, 73, 54, 17), (71, 63, 14, 13), (69, 62, -23, 8), (55, 66, -49, 0.4)],
            sign,
            0.5,
        )
        lock(
            [(61, 30, 67, 3), (76, 43, 28, 16), (79, 43, -11, 12), (70, 53, -42, 8), (56, 59, -57, 0.4)],
            sign,
            0.67,
        )
        lock([(66, 9, 60, 2), (84, 16, 21, 13), (87, 11, -9, 11), (104, 1, -23, 0.25)], sign, 0.95)
        if fine:
            lock([(57, 71, 52, 3), (67, 61, 23, 10), (73, 51, 2, 6), (58, 61, -32, 0.4)], sign, 0.5)
            lock([(65, -6, 56, 3), (89, -14, 30, 8), (92, -10, 4, 8), (99, -12, -19, 0.4)], sign, 0.92)
        braid = [
            (61, -23, -45, 10),
            (74, -4, -62, 18),
            (80, 13, -78, 20),
            (86, 32, -94, 19),
            (89, 47, -111, 16),
            (87, 58, -130, 12),
            (89, 71, -147, 18),
            (85, 78, -158, 15),
            (76, 82, -166, 12),
            (67, 82, -170, 0.45),
        ]
        tie_x, tie_depth, tie_height, tie_radius = braid[5]
        if not fine:
            braid = [braid[index] for index in (0, 1, 3, 4, 5, 6, 8, 9)]
        number = 10 if fine else 6
        surface(
            [
                [
                    (
                        sign * (east + width * cos(tau * index / number)),
                        front + width * 0.94 * sin(tau * index / number),
                        height,
                    )
                    for index in range(number)
                ]
                for east, front, height, width in braid
            ],
            "braid",
            True,
        )
        ribbon = []
        for x, offset, size in [(-23, 9, 3), (-16, 6, 9), (0, 0, 6), (16, 6, 9), (23, 9, 2)]:
            # Curve the bow over the braid so it stays attached in low-angle views.
            depth = tie_depth + tie_radius - 0.019 * x * x
            ribbon.append(
                [
                    (sign * (tie_x + x), depth - 0.7 * rise + 3 * (1 - abs(t)), tie_height + rise)
                    for t in (-1, 0, 1)
                    for rise in [offset + t * size]
                ]
            )
        surface(ribbon, "braid")
    surface(
        [
            [(east, depth, up + amount * width) for amount in [-1, 1]]
            for east, depth, up, width in [
                (0, 14, 105, 2),
                (-15, 18, 123, 3),
                (-38, 20, 131, 3),
                (-56, 19, 124, 2),
                (-69, 16, 109, 0.4),
            ]
        ],
        "front",
    )
    for patch in [
        [
            (45, 92, 27, 1),
            (48, 92, 28, 6),
            (53, 92, 30, 8),
            (62, 90, 31, 7),
            (68, 87, 32, 3),
            (73, 83, 34, 0.4),
        ],
        [(67, 88, 33, 0.5), (69, 86, 37, 3), (72, 84, 41, 0.1)],
        [(71, 84, 34, 0.2), (74, 82, 36, 2.5), (78, 81, 38, 0.2)],
        [(50, 93, 43, 0.25), (52, 91, 44, 2), (54, 91, 44, 0.25)],
        [(55, 90, 48, 0.25), (58, 90, 48, 2), (60, 89, 49, 0.25)],
    ]:
        surface(
            [
                [(east, depth + 3 * (1 - abs(t)), height + radius * t) for t in (-1, 0, 1)]
                for east, depth, height, radius in patch
            ],
            "pin",
        )
