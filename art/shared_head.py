"""Transfer the VRoid face and its silhouette to both in-game levels of detail."""

import json
from functools import lru_cache
from pathlib import Path

PROFILE = Path(__file__).with_name("profile.json")
FINE = [96, 83, 64, 43, 22, 5, -8, -24, -35, -44, -49, -55, -62, -68, -75, -81, -87, -90.65]
COARSE = [96, 70, 38, 5, -24, -35, -44, -52, -62, -74, -84, -90.65]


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


def build_profile(face, scalp):
    meshes = [(face, {1, 7}), (scalp, {0})]
    rows = {}
    for height in sorted(set(FINE + COARSE)):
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
            front.append(round(max(depths), 4))
            back.append(round(min(depths), 4))
        front[-1] = back[-1] = round((front[-1] + back[-1]) * 0.5, 4)
        if -90.5 < height <= -49:
            (neck,) = registration(
                [(-91, 65), (-87, 43), (-82, 32), (-68, 5), (-55, -34), (-49, -58)], height
            )
            back = [
                round(neck + (back[-1] - neck) * (1 - (1 - (step / 20.0) ** 2) ** 0.5), 4)
                for step in range(21)
            ]
        rows[str(height)] = [round(width, 4), front, back]
    PROFILE.write_text(json.dumps(rows, separators=(",", ":")) + "\n")


@lru_cache(maxsize=1)
def profile():
    return json.loads(PROFILE.read_text())


def ring(height, detailed, reverse):
    width, front, back = profile()[str(height)]
    side = [20, 18, 16, 12, 9, 6, 3, 0] if detailed else [20, 16, 9, 0]
    if reverse and detailed:
        side = [20, 18, 14, 8, 0]
    across = side + [-step for step in side[-2::-1]]
    if reverse:
        across.reverse()
    samples = back if reverse else front
    return [(width * step / 20.0, height, samples[abs(step)], step / 20.0) for step in across]


def triangles(detailed, front_only=False):
    for reverse in [False] if front_only else [False, True]:
        rows = [ring(height, detailed, reverse) for height in (FINE if detailed else COARSE)]
        for upper, lower in zip(rows, rows[1:]):
            for index in range(len(upper) - 1):
                yield reverse, (upper[index], upper[index + 1], lower[index + 1])
                yield reverse, (upper[index], lower[index + 1], lower[index])


def registration(rows, height):
    height = min(max(height, rows[0][0]), rows[-1][0])
    for start, end in zip(rows, rows[1:]):
        if height <= end[0]:
            factor = (height - start[0]) / (end[0] - start[0])
            return tuple(first + (last - first) * factor for first, last in zip(start[1:], end[1:]))
