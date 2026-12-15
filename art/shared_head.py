"""Build both levels of detail from the child or adult portrait."""

import json
from functools import lru_cache
from math import exp
from pathlib import Path

CHILD_PROFILE = Path(__file__).with_name("profile.json")
CHILD_FINE = [96, 83, 64, 43, 22, 3, -11, -29, -40, -46, -49, -51, -53, -56, -61, -66, -72, -76, -79]
CHILD_COARSE = [96, 70, 38, 3, -29, -40, -49, -55, -61, -72, -78]
CHILD_CHIN = (0.0, -81.4, 59.8, 0.0)

# Preserve the original v1.0.2 portrait separately from the chibi bake.
ADULT_PROFILE = Path(__file__).with_name("adult-profile.json")
ADULT_FINE = [96, 83, 64, 43, 22, 5, -8, -24, -35, -44, -49, -55, -62, -68, -75, -81, -87]
ADULT_COARSE = [96, 70, 38, 5, -24, -35, -44, -52, -62, -74, -84]
ADULT_CHIN = (0.0, -90.65, 65.0, 0.0)


def child_point(east, up, depth):
    """Shared proportions in game axes. Scale uniformly for each child's body."""
    return east * 2.04, up * 1.91, depth * 1.84


def cut(meshes, height):
    segments = []
    for mesh, slots in meshes:
        for poly in mesh.polygons:
            if poly.material_index not in slots:
                continue
            coords = [mesh.vertices[index].co * 1000 for index in poly.vertices]
            cuts = []
            for start, end in zip(coords, coords[1:] + coords[:1]):
                if (start.z <= height) != (end.z <= height):
                    point = start.lerp(end, (height - start.z) / (end.z - start.z))
                    cuts.append((point.x, -point.y))
            if len(cuts) == 2:
                segments.append(sorted(cuts))
    return segments


def smoothstep(low, high, value):
    t = min(1.0, max(0.0, (value - low) / (high - low)))
    return t * t * (3.0 - 2.0 * t)


def face_surface(x, z):
    """Continuous front of the face in mm, including a small nose and a rounded chin."""
    dome = 76.7 - 0.00145 * (z + 26.0) ** 2 - 0.0050 * x**2 - 0.00000074 * x**4
    chin = 0.0017 * max(0, -z - 40) ** 2 + 0.00043 * max(0, -z - 56) ** 3
    bridge = 2.7 * exp(-((x / 7.6) ** 2) - ((z + 42.0) / 11.0) ** 2)
    tip = 6.6 * exp(-((x / 7.0) ** 2) - ((z + 49.0) / 5.1) ** 2)
    lip = 0.75 * exp(-((x / 13.0) ** 2) - ((z + 62.0) / 6.0) ** 2)
    return dome - chin + bridge + tip + lip


def build_profile(face, scalp):
    meshes = [(face, {1, 7}), (scalp, {0})]
    rows = {}
    for height in sorted(set(CHILD_FINE + CHILD_COARSE)):
        segments = cut(meshes, height)
        width = min(max(end[0] for start, end in segments), -min(start[0] for start, end in segments))
        front, back = [], []
        for step in range(21):
            across = width * step / 20.0
            depths = [
                first + (last - first) * (target - left) / (right - left)
                for (left, first), (right, last) in segments
                for target in [across, -across]
                if left <= target <= right and right > left
            ]
            if not depths:
                depths = [front[-1], back[-1]]
            # The atlas paints the eyes. Cutting the open sockets directly would
            # put their recessed backs on the outside of the low-poly mesh.
            t = smoothstep(18, -11, height) * smoothstep(1, 0.72, step / 20)
            front.append(round(max(depths) * (1 - t) + face_surface(across, height) * t, 4))
            back.append(round(min(depths), 4))
        edge = (front[-1] + back[-1]) * 0.5
        if -76 <= height <= 22:
            (edge,) = registration([(-76, 46.8), (-65, 31), (-49, 18), (-29, 5), (22, 1)], height)
        front[-1] = back[-1] = round(edge, 4)
        if -81.2 < height <= -49:
            (neck,) = registration(
                [(-81.4, 60), (-79, 35), (-75, 21), (-66, 2), (-55, -34), (-49, -58)], height
            )
            back = [
                round(neck + (back[-1] - neck) * (1 - (1 - (step / 20.0) ** 2) ** 0.5), 4)
                for step in range(21)
            ]
        rows[str(height)] = [round(width, 4), front, back]
    CHILD_PROFILE.write_text(json.dumps(rows, separators=(",", ":")) + "\n")


@lru_cache(maxsize=2)
def profile(path):
    rows = json.loads(path.read_text())
    if path == ADULT_PROFILE:
        # Bridge the old open eye sockets for the painted eyelids. Keep the
        # original silhouette, brow, nose and lower face.
        brow, cheek = rows["-8"][1], rows["-44"][1]
        for height in (-24, -35):
            _, front, back = rows[str(height)]
            t = (-height - 8) / 36
            for i in range(1, len(front)):
                front[i] = brow[i] * (1 - t) + cheek[i] * t
            back[-1] = front[-1]
    return rows


def ring(path, height, detailed, reverse):
    width, front, back = profile(path)[str(height)]
    side = [20, 18, 16, 12, 9, 6, 3, 0] if detailed else [20, 16, 9, 0]
    if path == CHILD_PROFILE and not reverse and -55 <= height <= -40:
        # Concentrate samples at the tip without increasing the handheld budget.
        side = [20, 18, 16, 12, 8, 4, 1, 0] if detailed else [20, 15, 5, 0]
    if reverse and detailed:
        side = [20, 18, 14, 8, 0]
    across = side + [-step for step in side[-2::-1]]
    if reverse:
        across.reverse()
    samples = back if reverse else front
    return [(width * step / 20.0, height, samples[abs(step)], step / 20.0) for step in across]


def child_triangles(detailed):
    return triangles(CHILD_PROFILE, CHILD_FINE if detailed else CHILD_COARSE, CHILD_CHIN, detailed)


def adult_triangles(detailed):
    return triangles(ADULT_PROFILE, ADULT_FINE if detailed else ADULT_COARSE, ADULT_CHIN, detailed)


def triangles(path, heights, chin, detailed):
    for reverse in (False, True):
        rows = [ring(path, height, detailed, reverse) for height in heights]
        for upper, lower in zip(rows, rows[1:]):
            for index in range(len(upper) - 1):
                yield reverse, (upper[index], upper[index + 1], lower[index + 1])
                yield reverse, (upper[index], lower[index + 1], lower[index])
        # Front and back have different sample counts. Join both to one tip
        # so looking up from below cannot expose the inside of the head.
        for first, second in zip(rows[-1], rows[-1][1:]):
            yield reverse, (first, second, chin)


def registration(rows, height):
    height = min(max(height, rows[0][0]), rows[-1][0])
    for start, end in zip(rows, rows[1:]):
        if height <= end[0]:
            factor = (height - start[0]) / (end[0] - start[0])
            return tuple(first + (last - first) * factor for first, last in zip(start[1:], end[1:]))
