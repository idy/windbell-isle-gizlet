"""Sample the closed CityCart sculpt into shared front and rear strips at build time."""

from functools import lru_cache
import json
from pathlib import Path
from struct import iter_unpack, unpack_from


@lru_cache(maxsize=1)
def surface():
    data = Path(__file__).with_name("citycart-face.glb").read_bytes()
    end = 20 + unpack_from("<I", data, 12)[0]
    document = json.loads(data[20:end])
    part, = document["meshes"][0]["primitives"]

    def values(index, layout):
        accessor = document["accessors"][index]
        view = document["bufferViews"][accessor["bufferView"]]
        start = end + 8 + view.get("byteOffset", 0)
        return list(iter_unpack(layout, data[start:start + view["byteLength"]]))

    points = [(east / 0.00208, (0.697 - height) / 0.00208, depth / 0.00208)
              for east, height, depth in values(part["attributes"]["POSITION"], "<3f")]
    triangles = values(part["indices"], "<3H")
    neighbours = {}
    for triangle in triangles:
        for vertex in triangle:
            neighbours.setdefault(points[vertex], set()).update(points[index] for index in triangle)
    pending = [min(points, key=lambda point: point[1])]
    skull = set()
    while pending:
        point = pending.pop()
        if point not in skull:
            skull.add(point)
            pending.extend(neighbours[point] - skull)
    return [tuple(points[index] for index in triangle)
            for triangle in triangles if points[triangle[0]] in skull]


@lru_cache(maxsize=None)
def section(level):
    segments = []
    for face in surface():
        cuts = []
        for start, end in zip(face, face[1:] + face[:1]):
            if (start[1] <= level) != (end[1] <= level):
                weight = (level - start[1]) / (end[1] - start[1])
                cuts.append(tuple(start[axis] + (end[axis] - start[axis]) * weight for axis in (0, 2)))
        if cuts:
            segments.append(sorted(cuts))
    return segments


@lru_cache(maxsize=None)
def ring(level, detailed, reverse):
    segments = section(level)
    width = min(max(right[0] for left, right in segments), -min(left[0] for left, right in segments))
    lateral = (1., .925, .78, .61, .46, .31, .14, 0.) if detailed else (1., .78, .405, 0.)
    if reverse and detailed:
        lateral = (1., .92, .71, .38, 0.)
    row = []
    for fraction in lateral + tuple(-value for value in lateral[-2::-1]):
        fraction = -fraction if reverse else fraction
        across = fraction * width
        depths = [front + (back - front) * (across - left) / (right - left)
                  for (left, front), (right, back) in segments if left <= across <= right and right > left]
        depth = min(depths) if reverse else max(depths)
        if abs(fraction) == 1:
            depth = (min(depths) + max(depths)) / 2
        row.append((across, level, depth, fraction))
    return row


def triangles(detailed, front_only=False):
    levels = (-154.99, -138, -104, -64, -21, 2, 22, 43, 59, 76, 86, 99, 112, 124, 137, 148, 156, 160.99)
    if not detailed:
        levels = (-154.99, -112, -51, 2, 43, 59, 76, 92, 112, 134, 151, 160.99)
    for reverse in ([False] if front_only else [False, True]):
        rows = [ring(level, detailed, reverse) for level in levels]
        for upper, lower in zip(rows, rows[1:]):
            for index in range(len(upper) - 1):
                yield reverse, (upper[index], upper[index+1], lower[index+1])
                yield reverse, (upper[index], lower[index+1], lower[index])


def registration(rows, height):
    height = min(max(height, rows[0][0]), rows[-1][0])
    for start, end in zip(rows, rows[1:]):
        if height <= end[0]:
            factor = (height-start[0]) / (end[0]-start[0])
            return tuple(first + (last-first)*factor for first,last in zip(start[1:],end[1:]))
