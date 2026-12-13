use crate::{
    game::Game,
    mesh::{rgb, ring, Shape},
    props,
    world::*,
};
use glam::{vec2, vec3, Mat4, Quat, Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub fn pose(point: Vec3, angle: f32, scale: f32) -> Mat4 {
    Mat4::from_scale_rotation_translation(Vec3::splat(scale), Quat::from_rotation_y(angle), point)
}
pub fn stretch(point: Vec3, size: Vec3) -> Mat4 {
    Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, point)
}
pub fn line(start: Vec3, end: Vec3, width: f32) -> Mat4 {
    let axis = end - start;
    Mat4::from_scale_rotation_translation(
        vec3(width, axis.length(), width),
        Quat::from_rotation_arc(Vec3::Y, axis.normalize_or(Vec3::Y)),
        (start + end) * 0.5,
    )
}
pub fn seed(index: usize) -> f32 {
    let mut value = (index as u32).wrapping_mul(2654435761);
    value ^= value >> 16;
    value = value.wrapping_mul(2246822519);
    (value >> 8) as f32 / 16777216.
}
pub fn terrain() -> Shape {
    let mut geo = Shape::default();
    let sectors = 52;
    let step = TAU / sectors as f32;
    let rock = [0xb7abad, 0xd3c7b7, 0x9196a1, 0xc7bfa9, 0xaaaeb4];
    for index in 0..sectors {
        let angle = index as f32 * step;
        let edge = |az: f32, span: f32| {
            let mut point = ring(az) * shore(az) * span;
            point.y = land(point.xz());
            point
        };
        let start = edge(angle, 1.);
        let end = edge(angle + step, 1.);
        let ledge = start - Vec3::Y * 0.45;
        let last = end - Vec3::Y * 0.45;
        geo.quad(start, end, last, ledge, 0x7bb840);
        geo.quad(
            ledge,
            last,
            end * 1.02 - Vec3::Y * 4.,
            start * 1.02 - Vec3::Y * 4.,
            rock[index % 5],
        );
        for level in 0..17 {
            let from = level as f32 / 17.;
            let to = (level + 1) as f32 / 17.;
            let points = [
                edge(angle, from),
                edge(angle + step, from),
                edge(angle + step, to),
                edge(angle, to),
            ];
            let colors = points.map(|point| {
                let value = (point.x * 0.38).cos() * 0.5 + (point.z * 0.3).sin() * 0.45;
                let color = if value > 0.38 {
                    0xb7dc4e
                } else if value < -0.15 {
                    0x7bbb45
                } else {
                    0x9ecc40
                };
                rgb(color)
            });
            geo.face(&points, &colors);
        }
    }
    geo
}
pub fn routes() -> Shape {
    let mut geo = Shape::default();
    let mut pave = |from: Vec2, to: Vec2, width: f32| {
        let normal = (to - from).normalize().perp() * width;
        let pos = |point: Vec2| vec3(point.x, land(point) + 0.095, point.y);
        geo.quad(
            pos(from - normal),
            pos(from + normal),
            pos(to + normal),
            pos(to - normal),
            0xe3c682,
        );
        for sign in [-1., 1.] {
            let offset = normal * sign;
            geo.tri(
                pos(from + offset),
                pos(to + offset),
                pos(from.lerp(to, 0.45) + offset * 1.28),
                0xe7cf87,
            );
        }
    };
    for index in 0..72 {
        let angle = index as f32 * TAU / 72.;
        pave(
            ring(angle).xz() * 31.,
            ring(angle + TAU / 72.).xz() * 31.,
            1.18,
        );
    }
    for end in waypoints().into_iter().chain([vec2(5., 6.)]) {
        let start = vec2(1., 12.);
        let end = end.lerp(start, 0.13);
        for index in 0..26 {
            pave(
                start.lerp(end, index as f32 / 26.),
                start.lerp(end, (index + 1) as f32 / 26.),
                1.22,
            );
        }
    }
    geo
}
pub fn sky() -> Shape {
    let mut geo = Shape::default();
    let point = |angle: f32, elevation: f32| {
        (ring(angle) * elevation.cos() + Vec3::Y * elevation.sin()) * 240.
    };
    for index in 0..24 {
        let angle = index as f32 * TAU / 24.;
        let next = angle + TAU / 24.;
        for level in 0..7 {
            let low = level as f32 * PI / 7. - FRAC_PI_2;
            let high = low + PI / 7.;
            geo.quad(
                point(angle, low),
                point(angle, high),
                point(next, high),
                point(next, low),
                0xffffff,
            )
        }
    }
    geo
}
pub fn sea() -> Shape {
    let mut geo = Shape::default();
    for index in 0..24 {
        let angle = index as f32 * TAU / 24.;
        geo.tri(
            Vec3::ZERO,
            ring(angle + TAU / 24.) * 202.,
            ring(angle) * 202.,
            0x10c1cf,
        );
    }
    geo
}
pub fn reefs() -> Shape {
    let mut geo = Shape::default();
    for index in 0..15 {
        let angle = seed(index + 2) * TAU;
        let base = ring(angle) * (97. + seed(index + 31) * 48.);
        let radius = 6. + seed(index + 83) * 17.;
        for stack in 0..2 {
            let size = radius * (1. - stack as f32 * 0.28);
            let height = size * (0.2 + seed(index + stack + 22) * 0.57);
            let spot = base + ring(angle + FRAC_PI_2) * radius * stack as f32 * 0.71;
            geo.frustum(spot - Vec3::Y, height, size, size * 0.52, 5, 0x557d8e);
            geo.gem(
                spot + Vec3::Y * (height - 1.),
                vec3(size * 0.63, size * 0.24, size * 0.61),
                5,
                0x42a676,
            );
        }
    }
    geo
}
fn cliff(shape: &mut Shape, center: Vec3, size: Vec2, detail: bool) {
    let palette = [0xd5c5ae, 0xadb0b0, 0xaca29c, 0xe7d9b6, 0xbeb9ab, 0x91a1a4];
    let perimeter = if detail { 8 } else { 4 };
    for side in 0..4 {
        let outward = ring(side as f32 * FRAC_PI_2);
        let tangent = outward.cross(Vec3::Y);
        let length = tangent.xz().abs().dot(size);
        let root = center + outward * outward.xz().abs().dot(size) * 0.5;
        let vertex = |index: usize| {
            let key = (side * perimeter + index) % (4 * perimeter);
            let bevel = if index == 0 || index == perimeter {
                0.
            } else {
                seed(key + 153) * 0.43
            };
            let top =
                root + tangent * (index as f32 / perimeter as f32 - 0.5) * length + outward * bevel;
            let cap = top - Vec3::Y * (0.3 + seed(key + 36) * 0.74);
            let extent = 0.22 + seed(key + 70) * 0.85;
            let middle =
                cap - Vec3::Y * center.y * (0.1 + seed(key + 101) * 0.45) + outward * extent;
            let foot = middle * vec3(1., 0., 1.) + outward * (0.6 + seed(key + 6) * 0.84);
            [top, cap, middle, foot]
        };
        for index in 0..perimeter {
            let [high, cap, mid, base] = vertex(index);
            let [other, edge, bend, foot] = vertex(index + 1);
            let key = index + side * perimeter;
            shape.quad(
                high,
                other,
                edge,
                cap,
                if key % 3 == 0 { 0x84b93f } else { 0x689748 },
            );
            shape.tri(cap, edge, mid, palette[key % 6]);
            shape.tri(mid, edge, bend, palette[(key + 3) % 6]);
            shape.quad(mid, bend, foot, base, palette[(key + 5) % 6]);
            if detail && key % 3 == 1 {
                shape.gem(mid, vec3(1.12, 0.43, 1.32), 5, 0x659542);
            }
        }
    }
}
fn deck(shape: &mut Shape, slab: &Slab, detail: bool) {
    let width = slab.size.x;
    let depth = slab.size.y;
    let facing = width > depth;
    let wooden = matches!(
        slab.kind,
        Tile::Dock | Tile::Plank | Tile::Board | Tile::Shortcut
    );
    let deep = matches!(
        slab.kind,
        Tile::Stone | Tile::Tower | Tile::Grass | Tile::Climb
    );
    let color = match slab.kind {
        Tile::Grass => 0x92c847,
        Tile::Climb => 0xc7cf64,
        Tile::Reef => 0xc5c4a5,
        Tile::Tower | Tile::Stone => 0xffeac1,
        _ => 0xcb8952,
    };
    let center = slab.at;
    let overhang = slab.kind == Tile::Climb;
    let sink = if overhang {
        1.1
    } else if deep {
        center.y + 0.5
    } else {
        0.32
    };
    let origin = center - Vec3::Y * sink * 0.5;
    shape.block(
        origin,
        vec3(width, sink, depth),
        if deep { 0x9c9997 } else { 0x834831 },
    );
    shape.block(
        center - Vec3::Y * 0.07,
        vec3(width + 0.08, 0.16, depth + 0.08),
        color,
    );
    if matches!(slab.kind, Tile::Tower | Tile::Grass)
        || (slab.kind == Tile::Stone && center.y > 12. && width >= 10.)
        || (overhang && depth > 5.)
    {
        cliff(shape, center, slab.size, detail);
    }
    if overhang && center.z < -60. {
        shape.frustum(
            center - Vec3::Y * center.y,
            center.y - 0.22,
            2.1,
            1.72,
            6,
            0xa6a69b,
        );
    }
    if !detail {
        return;
    }
    if wooden || slab.kind == Tile::Stone {
        let (axis, cross, length, span) = if facing {
            (Vec3::X, Vec3::Z, width, depth)
        } else {
            (Vec3::Z, Vec3::X, depth, width)
        };
        let count = (length / if wooden { 0.54 } else { 1.7 }).round() as usize;
        for index in 0..count {
            let at = center + axis * (index as f32 / count as f32 - 0.5) * length + Vec3::Y * 0.017;
            let offset = cross * span * 0.5;
            shape.quad(
                at - offset,
                at + offset,
                at + offset + axis * 0.032,
                at - offset + axis * 0.032,
                if wooden { 0x98532d } else { 0xc4ab8d },
            );
            if wooden {
                let edge = axis * (length / count as f32);
                let plank = at + axis * 0.036;
                shape.quad(
                    plank - offset,
                    plank + offset,
                    at + edge + offset,
                    at + edge - offset,
                    [0xd99858, 0xdc995a, 0xe1a562, 0xca8550][index % 4],
                );
                for sign in [-1., 1.] {
                    let at = at + edge * 0.53 + offset * sign * 0.87 + Vec3::Y * 0.012;
                    shape.tri(
                        at - axis * 0.08,
                        at + axis * 0.08,
                        at + cross * 0.11 * sign,
                        0x754528,
                    );
                    let grain = at - offset * sign * 0.24;
                    shape.tri(
                        grain - axis * 0.022,
                        grain + axis * 0.031,
                        grain - offset * sign * seed(index),
                        0xefbc77,
                    );
                }
            }
        }
        if wooden && slab.kind != Tile::Board {
            for sign in [-1., 1.] {
                let count = (length / 3.4).ceil() as usize;
                for index in 0..=count {
                    let at = center
                        + axis * (index as f32 / count as f32 - 0.5) * (length - 0.32)
                        + cross * (span * 0.5 - 0.05) * sign;
                    shape.frustum(
                        at - Vec3::Y * (center.y + 0.15),
                        center.y + 0.7,
                        0.115,
                        0.13,
                        4,
                        0x955432,
                    );
                    shape.frustum(at + Vec3::Y * 0.37, 0.09, 0.14, 0.14, 4, 0xffc372);
                    if index < count && slab.kind == Tile::Dock {
                        let half = axis * ((length - 0.32) / count as f32 * 0.5);
                        let high = at + Vec3::Y * 0.45;
                        let middle = at + half + Vec3::Y * 0.18;
                        shape.beam(high, middle, 0.047, 0xffdd9a);
                        shape.beam(middle, high + half * 2., 0.047, 0xffdd9a);
                    }
                }
            }
        }
    }
    if matches!(slab.kind, Tile::Plank | Tile::Board) {
        for offset in [-0.91, 0.91] {
            shape.block(
                center + vec3(0., 0.033, offset),
                vec3(width, 0.014, 0.18),
                0xfffdd9,
            );
        }
    }
    if slab.kind == Tile::Climb {
        for sign in [-1., 1.] {
            let top = center + Vec3::Z * (depth * 0.5 + 0.12) + Vec3::X * sign * 0.64;
            shape.beam(top, top - Vec3::Y * (center.y - 3.), 0.1, 0x8c5836);
        }
        for index in 0..((center.y - 3.) / 0.68) as usize {
            let at =
                center + Vec3::Z * (depth * 0.5 + 0.035) - Vec3::Y * (0.25 + index as f32 * 0.68);
            shape.block(
                at,
                vec3(1.45, 0.13, 0.18),
                if index % 3 == 0 { 0xf4933b } else { 0xf5db9b },
            );
        }
    }
}
pub fn board() -> Shape {
    let mut geo = Shape::default();
    deck(
        &mut geo,
        &Slab {
            at: Vec3::ZERO,
            size: vec2(8., 2.45),
            kind: Tile::Board,
        },
        true,
    );
    geo
}
pub fn falls() -> Shape {
    let mut geo = Shape::default();
    for (east, width, south, top) in [
        (-21., 7., -67., 23.),
        (-14., 8., -70.6, 24.),
        (-7., 7., -67., 23.),
        (-25., 4., -64., 17.),
        (-3., 5., -66., 17.),
    ] {
        let bottom = vec3(east, 0., south);
        let lip = bottom + Vec3::Y * top - Vec3::Z * 1.15;
        let side = Vec3::X * width * 0.51;
        geo.quad(
            bottom - side,
            bottom + side,
            lip + side,
            lip - side,
            0xe3ffff,
        );
        for index in 0..8 {
            let at = bottom + side * (index as f32 * 0.25 - 0.88);
            geo.gem(at, vec3(1.1, 1.35 + seed(index) * 1.7, 1.), 4, 0xbbffff);
        }
    }
    geo
}
pub fn district(game: &Game, zone: usize, detail: bool) -> Shape {
    let mut geo = Shape::default();
    for tile in &game.tiles {
        if region(tile.at) == zone
            && !matches!(
                tile.kind,
                Tile::Board | Tile::Shortcut | Tile::Reef | Tile::Rope
            )
        {
            deck(&mut geo, tile, detail)
        }
    }
    let mut rocky = |at: Vec3, width: f32, height: f32| {
        geo.frustum(at - Vec3::Y, height + 1., width, width * 0.74, 5, 0x909da5);
        geo.frustum(
            at + Vec3::Y * height,
            0.44,
            width * 0.79,
            width * 0.69,
            5,
            0x80b84b,
        );
    };
    match zone {
        0 => {
            if detail {
                let home = props::house();
                for (index, house) in HOUSES.iter().enumerate() {
                    geo.append(
                        &home,
                        pose(*house, if index % 2 == 0 { 0.45 } else { -0.45 }, 1.),
                    );
                }
                let boat = props::boat();
                for (index, point) in [
                    vec3(-5.6, 1.83, 46.),
                    vec3(5.6, 1.83, 46.),
                    vec3(16., 1.83, 46.),
                ]
                .iter()
                .enumerate()
                {
                    geo.append(&boat, pose(*point, index as f32 * 0.8, 1.));
                }
            } else {
                for house in HOUSES {
                    geo.block(house + Vec3::Y * 1.5, vec3(4., 3., 4.), 0xffedd0);
                    geo.frustum(house + Vec3::Y * 3., 1.9, 3.3, 0., 4, 0xd8673c);
                }
            }
        }
        1 => {
            if detail {
                geo.append(&props::mill(), pose(MILL, FRAC_PI_2, 1.));
            } else {
                geo.frustum(MILL, 9., 3., 2.35, 8, 0xfff1cf);
                geo.frustum(MILL + Vec3::Y * 9., 3., 3.15, 0., 8, 0xce572e);
            }
        }
        2 => {
            for index in 0..11 {
                let east = -14. + (index as f32 - 5.) * 3.37;
                let edge = (index as f32 - 5.).abs();
                rocky(
                    vec3(east, 0., -78. + edge * 0.79),
                    4.8,
                    25. - edge * 1.28 + seed(index) * 4.,
                );
            }
            for at in [
                vec3(-25., 0., -61.),
                vec3(-3., 0., -59.),
                vec3(-4., 0., -47.),
                vec3(-20., 0., -45.),
            ] {
                rocky(at, 3.7, 5. + at.x.abs() % 6.);
            }
            if detail {
                let tree = props::tree();
                geo.append(&tree, pose(vec3(-16.6, 10.2, -46.), 0.2, 1.35));
                geo.append(&tree, pose(vec3(-19.4, 13.2, -67.33), 0., 1.12));
            }
        }
        3 => {
            for index in 0..9 {
                let east = 46.5 + index as f32 * 2.85;
                for south in [6.5, 9.5] {
                    geo.block(vec3(east, 3.31, south), vec3(0.44, 0.6, 0.44), 0xffdfad);
                    if detail {
                        geo.block(vec3(east, 3.58, south), vec3(0.5, 0.11, 0.5), 0x389ba8);
                    }
                }
            }
            if detail {
                geo.block(vec3(64., 4.4, 13.4), vec3(5., 0.74, 4.), 0xa6a69b);
                for east in [62., 66.] {
                    geo.block(vec3(east, 1.9, 14.4), vec3(1., 4.2, 1.), 0x91888a);
                }
            }
        }
        4 => {
            for index in 0..12 {
                let offset = ring(TAU * index as f32 / 12.);
                if offset.z > 0.35 || offset.x > 0.55 {
                    continue;
                }
                rocky(
                    SPIRE * vec3(1., 0., 1.) + offset * 6.,
                    3.95,
                    12. + seed(index) * 4.,
                );
            }
            geo.append(&props::arch(), pose(SPIRE - Vec3::Z * 1.6, 0., 2.13));
            for sign in [-1., 1.] {
                for index in 0..3 {
                    let at = vec3(
                        5. + sign * (4.6 + index as f32 * 2.1),
                        0.,
                        1. - index as f32 * 0.7,
                    );
                    let height = 8. + index as f32 * 1.7;
                    geo.frustum(at, height, 3.1, 1.7, 6, 0xacc1b5);
                    geo.gem(at + Vec3::Y * height, vec3(2.4, 1.6, 2.42), 6, 0x85b840);
                }
            }
            if detail {
                for sign in [-1., 1.] {
                    geo.frustum(VENT + Vec3::X * sign * 2.9, 2.72, 0.37, 0.23, 6, 0xffe3b7);
                    geo.gem(
                        VENT + Vec3::X * sign * 2.9 + Vec3::Y * 3.,
                        vec3(0.28, 0.66, 0.28),
                        5,
                        0xffa026,
                    );
                }
            }
        }
        _ => unreachable!(),
    }
    if (1..=3).contains(&zone) {
        let anchor = BELLS[zone - 1];
        let angle = [0., FRAC_PI_2, 0., -FRAC_PI_2][zone];
        if detail {
            geo.append(&props::arch(), pose(anchor, angle, 1.));
        } else {
            for sign in [-1., 1.] {
                geo.block(
                    anchor + Vec3::Y * 2. + ring(angle) * sign * 2.3,
                    vec3(0.5, 4., 0.5),
                    0xfff1c5,
                );
            }
            geo.block(
                anchor + Vec3::Y * 4.,
                ring(angle).abs() * 4.6 + Vec3::splat(0.5),
                0xfff1c5,
            );
        }
    }
    geo
}
pub fn flora() -> Vec<Vec3> {
    let mut places = Vec::new();
    for index in 0..500 {
        let point = ring(TAU * seed(482 + index)).xz() * (12. + seed(800 + index) * 30.);
        if path_dist(point) < 2.8
            || blocked(point, 2.)
            || point.y > 31.
            || point.distance(SPIRE.xz()) < 12.
            || places
                .iter()
                .any(|spot: &Vec3| spot.xz().distance(point) < 4.)
        {
            continue;
        }
        places.push(vec3(point.x, land(point) - 0.2, point.y));
    }
    places
}
pub fn far_tree() -> Shape {
    let mut geo = Shape::default();
    geo.frustum(Vec3::ZERO, 2.45, 0.24, 0.19, 4, 0x775b44);
    geo.gem(Vec3::Y * 2.35, vec3(2.06, 1.22, 2.04), 5, 0x4d9f59);
    geo.gem(vec3(0.38, 3.1, 0.16), vec3(1.48, 1.14, 1.48), 5, 0x9dc841);
    geo
}
pub fn meadow(sparse: bool) -> Shape {
    let mut geo = Shape::default();
    for index in 0..if sparse { 10 } else { 26 } {
        let root = vec3(
            seed(index + 60) * 3.2 - 1.6,
            -0.08,
            seed(index + 502) * 3.2 - 1.6,
        );
        let width = ring(seed(index) * TAU) * if sparse { 0.154 } else { 0.123 };
        let height = Vec3::Y * (0.28 + seed(index + 35) * 0.37);
        let color = if index % 4 == 0 {
            0xf7eb6b
        } else if index % 2 == 0 {
            0x9dd83c
        } else {
            0x68b638
        };
        geo.tri(
            root - width,
            root + height + Vec3::X * 0.16,
            root + width,
            color,
        );
        if !sparse && index % 5 == 0 {
            geo.gem(
                root + height + Vec3::X * 0.16,
                vec3(0.102, 0.062, 0.102),
                3,
                0xfffbed,
            );
        }
    }
    geo
}
pub fn windstrip() -> Shape {
    let mut geo = Shape::default();
    for index in 0..16 {
        let step = index as f32 / 16.;
        let point = |phase: f32| ring(phase * 4.5) + Vec3::Y * phase * 0.8;
        let pos = point(step);
        let next = point(step + 1. / 16.);
        let thick = Vec3::Y * (step * PI).sin() * 0.055;
        geo.quad(pos, pos + thick, next + thick, next, 0xc4fff4)
    }
    geo
}

pub fn ladder(game: &Game) -> Shape {
    let mut geo = Shape::default();
    for tile in &game.tiles {
        if tile.kind == Tile::Rope {
            geo.block(
                tile.at - Vec3::Y * 0.12,
                vec3(tile.size.x, 0.25, tile.size.y),
                0x9e6537,
            );
            for index in 0..tile.size.y as usize {
                let at = tile.at + Vec3::Z * (index as f32 - tile.size.y * 0.5 + 0.5);
                geo.block(at, vec3(tile.size.x + 0.06, 0.06, 0.92), 0xd69152);
            }
        }
    }
    let top = vec3(-11.15, 9.4, -65.24);
    for side in [-0.52, 0.52] {
        geo.beam(
            top + Vec3::X * side,
            top + Vec3::X * side - Vec3::Y * 6.4,
            0.115,
            0xffbe69,
        );
    }
    for index in 0..11 {
        geo.block(
            top - Vec3::Y * (index as f32 * 0.56 + 0.26),
            vec3(1.29, 0.135, 0.14),
            0xe98e34,
        );
    }
    geo
}
