use crate::mesh::{rgb, Shape};
use glam::{vec3, Vec3};
use std::f32::consts::{PI, TAU};

const CANVAS: u32 = 0xfff5d8;
const TIMBER: u32 = 0x824432;
const OAK: u32 = 0xbc7040;
const GOLD: u32 = 0xffc049;
const BRASS: u32 = 0xc97a25;
const AZURE: u32 = 0x2265bb;
const SCARLET: u32 = 0xf33f2b;
const INK: u32 = 0x23314c;
const SIDES: [f32; 2] = [-1., 1.];

fn paint<const COUNT: usize>(shape: &mut Shape, points: [Vec3; COUNT], colors: [u32; COUNT]) {
    shape.face(&points, &colors.map(rgb));
}

fn wash(shape: &mut Shape, center: Vec3, across: Vec3, up: Vec3, bottom: u32, top: u32) {
    let left = center - across * 0.5;
    let right = center + across * 0.5;
    let rise = up * 0.5;
    paint(
        shape,
        [left - rise, right - rise, right + rise, left + rise],
        [bottom, bottom, top, top],
    );
}

fn panel(shape: &mut Shape, center: Vec3, across: Vec3, up: Vec3, color: u32) {
    wash(shape, center, across, up, color, color);
}

fn cottage_window(shape: &mut Shape, center: Vec3, normal: Vec3, width: f32, height: f32) {
    let across = Vec3::Y.cross(normal) * width;
    let up = Vec3::Y * height;
    let face = center + normal * 0.018;
    wash(shape, face, across * 1.21, up * 1.19, 0xffe3aa, 0xb06434);
    wash(shape, face + normal * 0.015, across, up, 0x287d89, 0x192343);
    for side in SIDES {
        let hinge = center + across * (side * 0.598) + normal * 0.002;
        let free = hinge + across * (side * 0.43) + normal * 0.168;
        paint(
            shape,
            [
                hinge - up * 0.52,
                free - up * 0.52,
                free + up * 0.52,
                hinge + up * 0.52,
            ],
            [0x0b5754, 0x1c7d70, 0x39b9a8, 0x147b79],
        );
    }
    panel(
        shape,
        face + normal * 0.031 + up * 0.088,
        across,
        up * 0.071,
        0xffd581,
    );
    if normal == Vec3::Z {
        panel(shape, face + normal * 0.035, across * 0.084, up, 0xffe9ab);
        wash(
            shape,
            face - up * 0.613 + normal * 0.198,
            across * 1.95,
            up * 0.204,
            0x69351d,
            0xc56c36,
        );
    }
}

fn cottage_gable(shape: &mut Shape) {
    let point = |across: f32, rise, depth| vec3(across - 0.817, rise, depth);
    let peak = point(0., 4.21, 2.316);
    let back = point(0., 4.21, 0.051);
    let left = point(-1.099, 2.733, 2.316);
    let right = point(1.099, 2.733, 2.316);
    paint(shape, [left, right, peak], [0xffe5ac, 0xfff1c7, 0xd49454]);
    for edge in [left, right] {
        let rear = edge - Vec3::Z * 2.265;
        paint(
            shape,
            [edge, rear, back, peak],
            [0xb13421, 0xdd5137, 0xf78637, 0xff9960],
        );
        wash(
            shape,
            (edge + peak) * 0.5 + Vec3::Z * 0.022,
            peak - edge,
            Vec3::Y * 0.187,
            0x743722,
            0xe89343,
        );
    }
    wash(
        shape,
        point(0., 2.742, 2.348),
        Vec3::X * 2.158,
        Vec3::Y * 0.179,
        0x512927,
        0xb9692d,
    );
    let middle = point(0., 3.188, 2.359);
    for (size, depth, shade) in [(0.361, 0., 0xba672f), (0.258, 0.013, 0x184863)] {
        let origin = middle + Vec3::Z * depth;
        shape.quad(
            origin - Vec3::Y * size,
            origin + Vec3::X * size,
            origin + Vec3::Y * size,
            origin - Vec3::X * size,
            shade,
        );
    }
    panel(
        shape,
        middle + Vec3::Z * 0.023,
        Vec3::X * 0.501,
        Vec3::Y * 0.052,
        GOLD,
    );
    panel(
        shape,
        middle + Vec3::Z * 0.023,
        Vec3::X * 0.053,
        Vec3::Y * 0.498,
        GOLD,
    );
}

pub fn house() -> Shape {
    let mut shape = Shape::default();
    let ridge = vec3(0., 4.393, -0.21);
    for side in SIDES {
        let end = Vec3::X * side;
        let outward = Vec3::Z * side;
        wash(
            &mut shape,
            end * 2. + Vec3::Y * 1.44,
            -outward * 3.72,
            Vec3::Y * 2.88,
            0xf4bd77,
            0xfff5d5,
        );
        wash(
            &mut shape,
            outward * 1.86 + Vec3::Y * 1.44,
            end * 4.,
            Vec3::Y * 2.88,
            0xffefbf,
            0xf4bc74,
        );
        shape.tri(
            end * 2. + outward * 1.86 + Vec3::Y * 2.88,
            end * 2. - outward * 1.86 + Vec3::Y * 2.88,
            end * 2. + ridge,
            0xffe3ae,
        );
        wash(
            &mut shape,
            end * 2.017 + Vec3::Y * 2.702,
            -outward * 3.72,
            Vec3::Y * 0.169,
            TIMBER,
            0xb86e38,
        );
        wash(
            &mut shape,
            end * 2.012 + Vec3::Y * 0.204,
            -outward * 3.72,
            Vec3::Y * 0.408,
            0xbe7748,
            0xe2a466,
        );
        wash(
            &mut shape,
            outward * 1.87 + Vec3::Y * 0.204,
            end * 4.,
            Vec3::Y * 0.408,
            0xb5754c,
            0xeab477,
        );
        wash(
            &mut shape,
            end * 2.021 + vec3(0., 3.28, -0.15),
            -outward * 0.469,
            Vec3::Y * 0.726,
            0x228080,
            0x1d3140,
        );
        cottage_window(&mut shape, end * 2. + Vec3::Y * 1.569, end, 0.946, 1.223);
        let post = vec3(1.915 * side, 1.379, 1.889);
        wash(
            &mut shape,
            post,
            Vec3::X * 0.151,
            Vec3::Y * 2.758,
            0x7e3820,
            0xae6530,
        );
        let eave = outward * 2.255 + Vec3::Y * 2.739;
        let span = end * 4.578;
        wash(
            &mut shape,
            eave - Vec3::Y * 0.089,
            span,
            Vec3::Y * 0.178,
            0x6b3622,
            0xb25325,
        );
        let courses = if side > 0. { 4 } else { 2 };
        for index in 0..courses {
            let start = eave.lerp(ridge, index as f32 / courses as f32);
            let next = eave.lerp(ridge, (index + 1) as f32 / courses as f32);
            paint(
                &mut shape,
                [
                    start - span * 0.5,
                    start + span * 0.5,
                    next + span * 0.5,
                    next - span * 0.5,
                ],
                [0xf0662c, 0xff8b45, 0xc43f28, 0xa72b23],
            );
        }
        for direction in SIDES {
            let edge = span * direction * 0.5;
            wash(
                &mut shape,
                edge + (eave + ridge) * 0.5 - Vec3::Y * 0.088,
                ridge - eave,
                Vec3::Y * 0.18,
                0x632a21,
                0xb44d29,
            );
        }
    }
    wash(
        &mut shape,
        vec3(0., 1.654, -1.887),
        Vec3::X * 0.771,
        Vec3::Y * 1.082,
        0x368899,
        INK,
    );
    wash(
        &mut shape,
        ridge + vec3(0., 0.014, 0.035),
        Vec3::X * 4.723,
        vec3(0., 0.142, -0.172),
        0xc73d29,
        0xffac60,
    );
    for (base, top, width, shade, highlight) in [
        (3.695, 4.968, 0.465, 0xc98155, 0xffedbf),
        (4.968, 5.168, 0.664, 0x963122, 0xe4622a),
    ] {
        for normal in [Vec3::Z, Vec3::X, -Vec3::Z, -Vec3::X] {
            wash(
                &mut shape,
                vec3(1.347, (base + top) * 0.5, -0.458) + normal * width * 0.5,
                Vec3::Y.cross(normal) * width,
                Vec3::Y * (top - base),
                shade,
                highlight,
            );
        }
    }
    panel(
        &mut shape,
        vec3(1.347, 5.168, -0.458),
        Vec3::X * 0.664,
        Vec3::Z * 0.664,
        0x813628,
    );
    cottage_gable(&mut shape);
    cottage_window(&mut shape, vec3(-0.817, 1.58, 1.86), Vec3::Z, 0.953, 1.198);
    let door = |across, height, depth| vec3(0.915 + across, height, depth);
    wash(
        &mut shape,
        door(0., 1.088, 1.889),
        Vec3::X * 1.269,
        Vec3::Y * 2.176,
        0xa3502a,
        0x703525,
    );
    wash(
        &mut shape,
        door(0., 1.031, 1.921),
        Vec3::X * 1.023,
        Vec3::Y * 2.062,
        0x08474d,
        0x2f9d8c,
    );
    panel(
        &mut shape,
        door(0.319, 0.913, 1.943),
        Vec3::X * 0.097,
        Vec3::Y * 0.171,
        GOLD,
    );
    let light = door(0., 1.566, 1.94);
    shape.quad(
        light - Vec3::Y * 0.251,
        light + Vec3::X * 0.218,
        light + Vec3::Y * 0.251,
        light - Vec3::X * 0.218,
        0xffdf82,
    );
    for index in 0..5 {
        let stripe = 0.316 * (index as f32 - 2.);
        let (body, hem) = if index % 2 == 0 {
            (0xff7649, 0xca3925)
        } else {
            (0xfff2c0, 0xffbf68)
        };
        wash(
            &mut shape,
            door(stripe, 2.348, 2.209),
            Vec3::X * 0.316,
            vec3(0., 0.411, -0.735),
            body,
            hem,
        );
        shape.tri(
            door(stripe - 0.158, 2.143, 2.577),
            door(stripe + 0.158, 2.143, 2.577),
            door(stripe, 1.984, 2.625),
            hem,
        );
    }
    for (center, width, drop, slope) in [
        (vec3(-1.416, 0.96, 2.154), 0.471, 0.247, 0.08),
        (vec3(-0.756, 1.01, 2.183), 0.543, 0.224, -0.079),
        (vec3(-0.148, 0.943, 2.159), 0.326, 0.45, 0.04),
        (vec3(-1.912, 2.666, 2.254), 0.424, 0.587, -0.145),
        (vec3(-1.992, 2.179, 2.046), 0.269, 0.471, 0.054),
        (vec3(-1.597, 2.921, 2.35), 0.292, 0.256, -0.046),
    ] {
        let left = center + vec3(-width, slope, -0.136);
        let right = center + vec3(width, -slope, -0.106);
        let crest = center + vec3(0.091, 0.221, -0.039);
        let tip = center + vec3(-slope, -drop, 0.008);
        let heart = center + vec3(-0.017, 0.023, 0.075);
        paint(
            &mut shape,
            [left, heart, right, crest],
            [0x347b26, 0x7bb11f, 0x568824, 0xe1ea3c],
        );
        paint(
            &mut shape,
            [left, tip, heart],
            [0x347b26, 0x085541, 0x82b72d],
        );
        paint(
            &mut shape,
            [heart, tip + vec3(width * 0.61, 0.116, -0.027), right],
            [0x78a926, 0x164d38, 0x32711f],
        );
        let bloom = heart + vec3(slope, 0.032, 0.026);
        paint(
            &mut shape,
            [
                bloom - Vec3::X * 0.121,
                bloom - Vec3::Y * 0.087,
                bloom + Vec3::X * 0.132,
                bloom + Vec3::Y * 0.125,
            ],
            [0xff4d49, 0xdb1641, 0xff633e, 0xffbd86],
        );
    }
    shape
}

fn spoke(index: usize, count: usize, axis: Vec3) -> Vec3 {
    let angle = TAU * (index as f32 - 0.5) / count as f32;
    Vec3::X * angle.sin() + Vec3::X.cross(axis) * angle.cos()
}

fn turned(
    shape: &mut Shape,
    axis: Vec3,
    sides: usize,
    start: (f32, f32),
    profile: &[(f32, f32, u32, u32)],
) {
    for index in 0..sides {
        let left = spoke(index, sides, axis);
        let right = spoke((index + 1) % sides, sides, axis);
        let (mut height, mut radius) = start;
        for &(next, extent, lower, upper) in profile {
            let base = axis * height;
            let top = axis * next;
            if extent == 0. {
                paint(
                    shape,
                    [base + left * radius, base + right * radius, top],
                    [lower, lower, upper],
                );
            } else if radius == 0. {
                paint(
                    shape,
                    [base, top + right * extent, top + left * extent],
                    [lower, upper, upper],
                );
            } else {
                paint(
                    shape,
                    [
                        base + left * radius,
                        base + right * radius,
                        top + right * extent,
                        top + left * extent,
                    ],
                    [lower, lower, upper, upper],
                );
            }
            (height, radius) = (next, extent);
        }
    }
}

fn mill_opening(shape: &mut Shape, normal: Vec3, floor: f32, door: bool) {
    let across = Vec3::Y.cross(normal);
    let lift = Vec3::Y - normal * 0.082;
    let width = if door { 1.21 } else { 0.73 };
    let height = if door { 1.66 } else { 0.95 };
    let base = lift * floor + normal * 2.87;
    for (inset, color) in [(0., 0xbf8756), (0.095, INK)] {
        let span = across * (width - inset * 2.);
        let sill = base + normal * inset * 0.21;
        panel(
            shape,
            sill + lift * height * 0.5,
            span,
            lift * height,
            color,
        );
        let crown = sill + lift * height;
        let cap = crown + lift * (width * 0.32 - inset);
        shape.quad(
            crown - span * 0.5,
            crown + span * 0.5,
            cap + span * 0.25,
            cap - span * 0.25,
            color,
        );
    }
    if door {
        panel(
            shape,
            base + lift * 0.74 + normal * 0.04,
            across * 0.94,
            lift * 1.48,
            0x246868,
        );
        panel(
            shape,
            base + lift * 0.76 + normal * 0.056 + across * 0.29,
            across * 0.12,
            lift * 0.16,
            GOLD,
        );
    } else {
        panel(
            shape,
            base + lift * 0.68 + normal * 0.04,
            across * 0.57,
            lift * 0.065,
            CANVAS,
        );
    }
}

pub fn mill() -> Shape {
    let mut shape = Shape::default();
    turned(
        &mut shape,
        Vec3::Y,
        12,
        (0., 3.),
        &[
            (0.47, 3., 0xd5bf9e, 0xc99977),
            (0.59, 2.9, 0xffe4b1, 0xfff1cf),
            (8.02, 2.27, 0xffefd1, 0xf4bc75),
            (7.97, 2.7, TIMBER, 0x5a2820),
            (8.16, 2.7, 0x9f4232, 0xb3381c),
            (8.74, 1.95, 0xe35a32, 0xff923c),
            (8.83, 2.07, 0x9c392b, 0x7d3229),
            (9.49, 1.24, 0xf5753c, 0xa93124),
            (9.57, 1.35, 0xb7462c, 0x87321a),
            (10.84, 0., 0xdf4b31, 0xff9731),
        ],
    );
    shape.gem(vec3(0., 10.77, 0.), vec3(0.18, 0.37, 0.18), 4, GOLD);
    for step in 0..2 {
        let height = 0.235 * (step + 1) as f32;
        let depth = 3.48 - 0.33 * step as f32;
        panel(
            &mut shape,
            vec3(0., height - 0.1175, depth),
            Vec3::X * 1.55,
            Vec3::Y * 0.235,
            0xb5977d,
        );
        panel(
            &mut shape,
            vec3(0., height, depth - 0.165),
            Vec3::X * 1.55,
            -Vec3::Z * 0.33,
            0xffdea3,
        );
    }
    for side in SIDES {
        let wall = Vec3::X * (side * 0.775);
        panel(
            &mut shape,
            wall + vec3(0., 0.1175, 3.11),
            -Vec3::Z * side * 0.74,
            Vec3::Y * 0.235,
            0xb5977d,
        );
        panel(
            &mut shape,
            wall + vec3(0., 0.3525, 2.945),
            -Vec3::Z * side * 0.41,
            Vec3::Y * 0.235,
            0xb5977d,
        );
    }
    turned(
        &mut shape,
        Vec3::Y,
        12,
        (3.37, 2.62),
        &[
            (3.37, 3.27, 0x703d30, 0x4c2b2a),
            (3.58, 3.27, 0x925036, 0xd98344),
            (3.58, 2.59, 0xdb9457, 0x915032),
        ],
    );
    for index in 0..12 {
        let left = spoke(index, 12, Vec3::Y);
        let right = spoke((index + 1) % 12, 12, Vec3::Y);
        let normal = (left + right).normalize();
        let rail = |radial: Vec3| radial * 3.2 + Vec3::Y * 4.28;
        let upright = rail(left) - Vec3::Y * 0.32;
        panel(
            &mut shape,
            upright,
            Vec3::Y.cross(left) * 0.125,
            Vec3::Y * 0.82,
            TIMBER,
        );
        panel(&mut shape, upright, left * 0.125, Vec3::Y * 0.82, OAK);
        panel(
            &mut shape,
            (rail(left) + rail(right)) * 0.5,
            rail(right) - rail(left),
            Vec3::Y * 0.13,
            OAK,
        );
        let foot = left * 2.71 + Vec3::Y * 2.65;
        let brace = left * 3.16 + Vec3::Y * 3.37;
        let edge = Vec3::Y.cross(left) * 0.106;
        if index % 2 == 0 {
            shape.tri(foot - edge, foot + edge, brace, TIMBER);
            for side in SIDES {
                shape.tri(
                    foot + edge * side,
                    brace,
                    left * 2.6 + edge * side + Vec3::Y * 3.37,
                    OAK,
                );
            }
            mill_opening(
                &mut shape,
                normal,
                if index == 0 { 0.47 } else { 1.06 },
                index == 0,
            );
            mill_opening(
                &mut shape,
                normal,
                if index % 6 == 0 { 3.58 } else { 5.25 },
                index % 6 == 0,
            );
        }
    }
    shape
}

fn streamer(shape: &mut Shape, knots: &[(Vec3, Vec3)], colors: &[u32]) {
    for (index, pair) in knots.windows(2).enumerate() {
        let [(start, first), (end, last)] = [pair[0], pair[1]];
        let color = colors[index % colors.len()];
        let next = colors[(index + 1) % colors.len()];
        if last == Vec3::ZERO {
            paint(
                shape,
                [start - first, end, start + first],
                [color, next, color],
            );
        } else {
            paint(
                shape,
                [start - first, end - last, end + last, start + first],
                [color, next, next, color],
            );
        }
    }
}

pub fn rotor() -> Shape {
    let mut shape = Shape::default();
    for blade in 0..4 {
        let angle = blade as f32 * PI * 0.5;
        let along = vec3(-angle.sin(), angle.cos(), 0.);
        let across = along.cross(Vec3::Z) - Vec3::Z * 0.29;
        let point = |radius, offset, depth| along * radius + across * offset + Vec3::Z * depth;
        let width = |radius: f32| 0.31 + radius * 0.117;
        shape.beam(point(0.23, 0., -0.09), point(5.45, 0., -0.09), 0.21, TIMBER);
        for side in SIDES {
            let start = point(1.19, side * width(1.19), 0.065);
            let tip = point(5.34, side * width(5.34), 0.065);
            panel(
                &mut shape,
                (start + tip) * 0.5,
                across * 0.117,
                tip - start,
                OAK,
            );
            let guy = point(0.4, side * 0.09, 0.);
            panel(
                &mut shape,
                (guy + start) * 0.5,
                across * 0.077,
                start - guy,
                TIMBER,
            );
        }
        paint(
            &mut shape,
            [
                point(1.28, -width(1.28), 0.044),
                point(1.28, width(1.28), 0.044),
                point(5.28, width(5.28), 0.044),
                point(5.28, -width(5.28), 0.044),
            ],
            [0xeaa654, CANVAS, 0xfffffd, 0xffe1a2],
        );
        for rib in 0..5 {
            let radius = 1.28 + rib as f32;
            let half = width(radius);
            panel(
                &mut shape,
                point(radius, 0., 0.083),
                across * (2. * half + 0.22),
                along * 0.092,
                if rib == 4 { TIMBER } else { OAK },
            );
        }
        shape.quad(
            point(4.63, 0., 0.071),
            point(4.98, 0.22, 0.071),
            point(5.24, 0., 0.071),
            point(4.98, -0.22, 0.071),
            GOLD,
        );
        panel(
            &mut shape,
            point(3.28, 0., 0.06),
            across * 0.065,
            along * 4.06,
            0xca864a,
        );
        panel(
            &mut shape,
            point(4.98, 0., 0.054),
            across * 1.72,
            along * 0.25,
            AZURE,
        );
        panel(
            &mut shape,
            point(4.78, 0., 0.055),
            across * 1.71,
            along * 0.085,
            GOLD,
        );
    }
    turned(
        &mut shape,
        Vec3::Z,
        6,
        (-1.24, 0.),
        &[
            (-1.24, 0.42, 0x613930, 0x452a2b),
            (0.18, 0.55, TIMBER, 0xd07a37),
            (0.29, 0.44, GOLD, 0xfff08c),
            (0.46, 0.32, AZURE, 0x173e78),
            (0.54, 0., GOLD, 0xfff4af),
        ],
    );
    shape
}

pub fn wheel() -> Shape {
    let mut shape = Shape::default();
    for blade in 0..4 {
        let angle = 0.31 + PI * 0.5 * blade as f32;
        let along = vec3(-angle.sin(), angle.cos(), 0.);
        let across = along.cross(Vec3::Z) - Vec3::Z * 0.28;
        let point = |reach, offset, depth| along * reach + across * offset + Vec3::Z * depth;
        let cloth = |reach, offset| point(reach, offset, 0.);
        let crest = |reach, offset| point(reach, offset, 0.007);
        let heel = cloth(0.201, -0.016);
        let tack = cloth(0.236, 0.11);
        let peak = cloth(0.734, -0.144);
        let clew = cloth(0.731, 0.158);
        paint(
            &mut shape,
            [heel, tack, clew, peak],
            [0xf7c785, CANVAS, 0xfff6de, 0xfffffb],
        );
        paint(
            &mut shape,
            [
                point(0.048, 0.003, 0.014),
                point(0.055, 0.052, 0.014),
                point(0.757, -0.137, 0.014),
                point(0.757, -0.162, 0.014),
            ],
            [0x733521, 0xffb941, 0xffd479, 0x9b4420],
        );
        paint(
            &mut shape,
            [
                crest(0.726, -0.157),
                crest(0.724, 0.176),
                crest(0.748, 0.177),
                crest(0.75, -0.157),
            ],
            [0x8a4024, 0xb05320, 0xffda68, 0xffc048],
        );
        wash(
            &mut shape,
            (tack + clew) * 0.5 + Vec3::Z * 0.01,
            across * 0.015,
            clew - tack,
            BRASS,
            0xffde68,
        );
        let wave = [
            (crest(0.487, -0.083), crest(0.611, -0.115), 0x132f87),
            (crest(0.623, -0.014), crest(0.697, 0.009), 0x1f57b1),
            (crest(0.632, 0.047), crest(0.656, 0.118), 0x348eda),
            (crest(0.599, 0.054), crest(0.573, 0.083), 0x2656b9),
            (crest(0.611, 0.003), crest(0.58, 0.015), 0x142f85),
        ];
        for section in wave.windows(2) {
            let (inner, outer, start) = section[0];
            let (inside, outside, end) = section[1];
            paint(
                &mut shape,
                [inner, inside, outside, outer],
                [start, end, end, start],
            );
        }
        wash(
            &mut shape,
            point(0.405, 0.03, 0.008),
            across * 0.201,
            along * 0.014,
            0xcc8736,
            0xffda6a,
        );
    }
    for index in 0..6 {
        let first = spoke(index, 6, Vec3::Z);
        let next = spoke((index + 1) % 6, 6, Vec3::Z);
        let rim = |direction: Vec3| direction * 0.118 + Vec3::Z * 0.057;
        let setting = |direction: Vec3| direction * 0.069 + Vec3::Z * 0.092;
        paint(
            &mut shape,
            [rim(next), rim(first), -Vec3::Z * 0.124],
            [0xd07b2f, 0xc5782a, 0x703526],
        );
        paint(
            &mut shape,
            [rim(first), rim(next), setting(next), setting(first)],
            [0xa65f23, GOLD, 0xfff5ac, 0xffbb26],
        );
        paint(
            &mut shape,
            [setting(first), setting(next), Vec3::Z * 0.129],
            [0x152863, 0x1952ac, 0x5bf5ff],
        );
    }
    for side in SIDES {
        streamer(
            &mut shape,
            &[
                (vec3(0., 0., 0.08), Vec3::X * 0.034),
                (
                    vec3(0.006 + side * 0.047, -0.172, 0.095),
                    vec3(0.047, 0.01, 0.02),
                ),
                (
                    vec3(-0.108 + side * 0.046, -0.305, 0.139),
                    vec3(0.029, -0.026, 0.014),
                ),
                (
                    vec3(-0.13 + side * 0.076, -0.46, 0.105),
                    vec3(0.036, -0.007, -0.021),
                ),
                (
                    vec3(-0.04 + side * 0.034, -0.603 + side * 0.058, 0.087),
                    Vec3::ZERO,
                ),
            ],
            if side > 0. {
                &[0x173d91, 0x2164d8, 0x428deb, 0x184db8]
            } else {
                &[0x2964c2, 0x50cdff, 0x2597e8, 0x3255b5]
            },
        );
    }
    shape
}

pub fn bell() -> Shape {
    let mut shape = Shape::default();
    turned(
        &mut shape,
        Vec3::Y,
        8,
        (-0.58, 0.),
        &[
            (-1.076, 0.467, 0x66322b, 0x3c1e24),
            (-1.076, 0.55, 0xffb833, 0x99522d),
            (-1.007, 0.545, 0xffdf6b, 0xfff98c),
            (-0.939, 0.46, BRASS, 0xab5129),
            (-0.847, 0.414, 0xffce49, 0xffd25a),
            (-0.808, 0.4, 0x9f501f, 0x6d3019),
            (-0.39, 0.34, 0xd07119, 0xffe168),
            (-0.353, 0.358, 0x9e471d, 0xb65826),
            (-0.289, 0.337, 0xffdf62, 0xffefa4),
            (-0.161, 0., GOLD, 0xd87415),
        ],
    );
    for index in 0..8 {
        let angle = TAU * index as f32 / 8.;
        let normal = vec3(angle.sin(), 0., angle.cos());
        let across = Vec3::Y.cross(normal);
        let origin = normal * 0.346 - Vec3::Y * 0.6;
        let rise = (Vec3::Y - normal * 0.133) * 0.16;
        shape.quad(
            origin - rise,
            origin + across * 0.093,
            origin + rise,
            origin - across * 0.093,
            0xffe778,
        );
        let inset = origin + normal * 0.003;
        shape.tri(
            inset - across * 0.042,
            inset - rise * 0.57,
            inset + rise * 0.62,
            0xab511a,
        );
    }
    for axis in [Vec3::X, Vec3::Z] {
        panel(
            &mut shape,
            -Vec3::Y * 0.91,
            axis * 0.062,
            Vec3::Y * 0.69,
            0x833d20,
        );
        panel(
            &mut shape,
            -Vec3::Y * 0.11,
            axis * 0.096,
            Vec3::Y * 0.22,
            0x794029,
        );
    }
    shape.gem(vec3(0., -1.277, 0.), vec3(0.113, 0.123, 0.113), 4, BRASS);
    shape.gem(vec3(0., -0.152, 0.), vec3(0.13, 0.121, 0.13), 3, 0xffc338);
    shape
}

fn wave(shape: &mut Shape, origin: Vec3, normal: Vec3) {
    let mark = |across, rise| origin + Vec3::Y.cross(normal) * across + Vec3::Y * rise;
    let crest = mark(0.086, 0.38);
    shape.quad(
        mark(-0.34, 0.),
        mark(-0.12, 0.),
        crest,
        mark(-0.064, 0.458),
        AZURE,
    );
    shape.quad(
        mark(-0.064, 0.458),
        crest,
        mark(0.249, 0.39),
        mark(0.114, 0.538),
        AZURE,
    );
    shape.quad(
        crest,
        mark(0.143, 0.21),
        mark(0.26, 0.283),
        mark(0.249, 0.39),
        AZURE,
    );
    shape.tri(mark(-0.057, 0.), mark(0.32, 0.), mark(0.035, 0.176), AZURE);
}

fn arch_stones(shape: &mut Shape) {
    for segment in 0..9 {
        let key = segment == 4;
        let inner = if key { 1.996 } else { 2.02 };
        let outer = if key { 2.767 } else { 2.64 };
        let depth = if key { 0.586 } else { 0.465 };
        let shade = match segment {
            4 => 0xffda87,
            1 | 5 | 7 => 0xf2e2c4,
            3 => 0xe9d4b1,
            _ => 0xfff3d9,
        };
        let point = |index: usize, radius, offset| {
            let angle = PI * index as f32 / 9.;
            vec3(angle.cos() * radius, 1.91 + angle.sin() * radius, offset)
        };
        let start = |radius, offset| point(segment, radius, offset);
        let end = |radius, offset| point(segment + 1, radius, offset);
        shape.quad(
            start(outer, depth),
            start(outer, -depth),
            end(outer, -depth),
            end(outer, depth),
            shade,
        );
        shape.quad(
            start(inner, -depth),
            start(inner, depth),
            end(inner, depth),
            end(inner, -depth),
            0xc3c6bc,
        );
        for side in SIDES {
            let front = depth * side;
            let face = front + side * 0.025;
            paint(
                shape,
                [
                    start(inner, front),
                    start(outer, front),
                    end(outer, front),
                    end(inner, front),
                ],
                [0xddbd98, shade, shade, 0xffebbd],
            );
            shape.quad(
                start(inner, face),
                start(inner + 0.109, face),
                end(inner + 0.109, face),
                end(inner, face),
                0x418fb8,
            );
            if key {
                let center = vec3(0., 4.245, front + 0.032 * side);
                shape.quad(
                    center - Vec3::Y * 0.28,
                    center + Vec3::X * 0.174,
                    center + Vec3::Y * 0.28,
                    center - Vec3::X * 0.174,
                    AZURE,
                );
            } else if side > 0. {
                shape.quad(
                    start(outer - 0.133, face),
                    start(outer - 0.079, face),
                    end(outer - 0.079, face),
                    end(outer - 0.133, face),
                    0xe6a653,
                );
            }
        }
        if key {
            shape.quad(
                start(inner, -depth),
                start(outer, -depth),
                start(outer, depth),
                start(inner, depth),
                BRASS,
            );
            shape.quad(
                end(inner, depth),
                end(outer, depth),
                end(outer, -depth),
                end(inner, -depth),
                BRASS,
            );
        }
    }
}

pub fn arch() -> Shape {
    let mut shape = Shape::default();
    arch_stones(&mut shape);
    for side in SIDES {
        let pillar = Vec3::X * (side * 2.3);
        shape.block(pillar + Vec3::Y * 0.215, vec3(1.14, 0.43, 1.28), 0xeed9b2);
        shape.block(pillar + Vec3::Y * 1.062, vec3(0.802, 1.274, 0.89), 0xfff0d0);
        shape.block(pillar + Vec3::Y * 1.775, vec3(1.08, 0.32, 1.16), 0xfff5de);
        for facing in SIDES {
            let normal = Vec3::Z * facing;
            wave(&mut shape, pillar + Vec3::Y * 0.46 + normal * 0.46, normal);
            panel(
                &mut shape,
                pillar + normal * 0.459 + Vec3::Y * 1.54,
                Vec3::X * 0.8 * facing,
                Vec3::Y * 0.15,
                AZURE,
            );
            panel(
                &mut shape,
                pillar + normal * 0.594 + Vec3::Y * 1.675,
                Vec3::X * 1.08 * facing,
                Vec3::Y * 0.061,
                GOLD,
            );
        }
        let knot = |distance, height, depth, half, twist| {
            (
                vec3(distance * side, height, depth),
                vec3(0., half * side, twist),
            )
        };
        let drift = (side + 1.) * 0.5;
        streamer(
            &mut shape,
            &[
                knot(0.28, 4.26, -0.52, 0.138, 0.01),
                knot(0.98, 3.545, -0.64, 0.28, -0.11),
                knot(1.63, 2.328, -0.649, 0.303, 0.049),
                knot(2.46, 1.916, -0.756, 0.224, 0.037),
                knot(2.96, 1.782, -0.449, 0.226, 0.198),
                knot(3.27, 1.56 + drift * 0.34, 0.143, 0.225, 0.061),
                knot(3.73, 1.516 + drift * 0.683, 0.398, 0.201, -0.086),
                knot(4.178, 1.645 + drift * 0.708, 0.259, 0.128, -0.166),
                knot(4.622, 1.709 + drift * 0.515, 0.059, 0.078, -0.201),
                knot(5.07, 1.547 + drift * 0.462, -0.184, 0.14, 0.076),
                knot(5.46, 1.255 + drift * 0.652, -0.158, 0.117, 0.048),
                knot(5.721, 1.195 + drift * 0.786, -0.014, 0.076, 0.024),
                knot(6.128 + drift * 0.29, 1.448 + drift * 0.927, 0.13, 0., 0.),
            ],
            &[
                0xa82233, 0xd52d2a, SCARLET, 0xff5933, 0xff7946, SCARLET, 0xfa5031, 0xec3d27,
                0xba1c2c, SCARLET, 0xff5933, 0xff7037,
            ],
        );
        streamer(
            &mut shape,
            &[
                knot(2.6, 1.799, -0.652, 0.15, -0.04),
                knot(3.51, 1.19, 0.044, 0.11, 0.077),
                knot(4.36, 0.947 + drift * 0.25, -0.07, 0.114, 0.039),
                knot(5.13, 1.04, 0.25, 0., 0.),
            ],
            &[0xb52939, SCARLET, 0xff7037],
        );
    }
    for (center, scale) in [
        (vec3(-2.37, 1.95, 0.34), 0.39),
        (vec3(-2.55, 1.72, 0.57), 0.239),
        (vec3(-2.445, 1.43, 0.47), 0.18),
        (vec3(2.48, 0.48, 0.37), 0.316),
        (vec3(2.152, 0.46, 0.538), 0.19),
        (vec3(1.7, 3.85, 0.29), 0.325),
        (vec3(1.85, 3.702, 0.507), 0.223),
        (vec3(1.99, 3.428, 0.482), 0.163),
    ] {
        shape.gem(
            center,
            vec3(1., 0.69, 0.94) * scale,
            4,
            if scale > 0.3 { 0x8cbb30 } else { 0x599533 },
        );
    }
    shape
}

pub fn sail() -> Shape {
    let mut shape = Shape::default();
    let center = Vec3::Y * 1.035;
    let roll = |index: usize| {
        let angle = (index as f32 - 0.5) * TAU / 8.;
        center + vec3(0., angle.sin(), angle.cos()) * 0.458
    };
    for index in 0..8 {
        let start = roll(index);
        let end = roll((index + 1) % 8);
        let half = Vec3::X * 1.235;
        let cloth = [
            0xff7422, 0xff9332, 0xffad39, 0xff8225, 0xf8621b, 0xea4e1e, 0xcc3a1c, 0xf3511e,
        ];
        let next = cloth[(index + 1) % cloth.len()];
        paint(
            &mut shape,
            [start - half, start + half, end + half, end - half],
            [cloth[index], cloth[index], next, next],
        );
        for side in SIDES {
            let middle = ((start + end) * 0.5 - center) * 1.022 + center;
            panel(
                &mut shape,
                middle + Vec3::X * side * 0.941,
                Vec3::X * 0.114,
                (end - start) * 1.022,
                0xffe67b,
            );
        }
    }
    for side in SIDES {
        let foot = Vec3::X * (side * 1.326);
        shape.block(foot + Vec3::Y * 0.821, vec3(0.208, 1.642, 0.24), TIMBER);
        let cap = |index| roll(index) + Vec3::X * 1.235 * side;
        for start in [1, 3, 5] {
            shape.quad(cap(0), cap(start), cap(start + 1), cap(start + 2), OAK);
        }
    }
    let mark = |across, rise: f32| center + vec3(across, rise, 0.44 - (rise.abs() - 0.175).max(0.));
    shape.tri(
        mark(-0.227, 0.175),
        mark(0.227, 0.175),
        mark(0., 0.363),
        0xfff29b,
    );
    shape.quad(
        mark(-0.46, -0.018),
        mark(0.46, -0.018),
        mark(0.227, 0.175),
        mark(-0.227, 0.175),
        0xffee92,
    );
    shape.quad(
        mark(-0.137, -0.175),
        mark(0.137, -0.175),
        mark(0.137, -0.018),
        mark(-0.137, -0.018),
        0xffd353,
    );
    shape.tri(
        mark(-0.137, -0.175),
        mark(0., -0.342),
        mark(0.137, -0.175),
        0xffe37a,
    );
    shape
}

fn flipper(shape: &mut Shape, outline: [Vec3; 6], ridge: Vec3, colors: [u32; 6]) {
    let keel = (outline[0] + outline[3]) * 0.5 - Vec3::Y * 0.055;
    for (index, color) in colors.into_iter().enumerate() {
        let first = outline[index];
        let last = outline[(index + 1) % 6];
        shape.tri(first, last, ridge, color);
        shape.tri(last, first, keel, 0xe9963d);
    }
}

pub fn whale() -> Shape {
    let mut shape = Shape::default();
    let sections = [
        (-1.438, 0.048, 0.233, 0.265),
        (-1.218, 0.063, 0.437, 0.477),
        (-0.759, 0.03, 0.571, 0.585),
        (-0.218, -0.026, 0.514, 0.522),
        (0.314, -0.142, 0.346, 0.378),
        (0.752, -0.109, 0.19, 0.22),
        (1.067, 0.044, 0.114, 0.143),
    ];
    let skin = |section: usize, index: usize| {
        let (length, rise, height, width) = sections[section];
        let angle = index as f32 * TAU / 10.;
        let cheek = if index == 3 || index == 7 { 0.108 } else { 0. };
        vec3(
            length,
            rise + height * (angle.cos() + cheek),
            width * angle.sin(),
        )
    };
    let cloth = [
        0x426dd4, 0x284daa, 0x233e8a, 0xffe8b7, 0xfff2d6, 0xfff2d6, 0xffe8b7, 0x233e8a, 0x284daa,
        0x426dd4,
    ];
    for (index, color) in cloth.into_iter().enumerate() {
        let next = (index + 1) % 10;
        shape.tri(
            vec3(-1.516, 0.017, 0.),
            skin(0, next),
            skin(0, index),
            color,
        );
        shape.tri(skin(6, index), skin(6, next), vec3(1.218, 0.114, 0.), color);
        for section in 0..6 {
            let sheen = match index {
                0 | 9 => 0x5f9cf7,
                1 | 8 => 0x3860c1,
                2 | 7 => 0x172d74,
                _ => 0xffedce,
            };
            let tint = |seam| match seam {
                1..=3 => sheen,
                _ => color,
            };
            let (nose, tail) = (tint(section), tint(section + 1));
            paint(
                &mut shape,
                [
                    skin(section, index),
                    skin(section, next),
                    skin(section + 1, next),
                    skin(section + 1, index),
                ],
                [nose, tail, tail, nose],
            );
        }
        if !(3..7).contains(&index) {
            let seam = |corner| {
                skin(2, corner)
                    + vec3(0., 0.006, 0.)
                    + (skin(2, corner) - vec3(-0.759, 0.03, 0.)) * 0.011
            };
            let middle = (seam(index) + seam(next)) * 0.5;
            let span = seam(next) - seam(index);
            panel(&mut shape, middle, span, Vec3::X * 0.021, GOLD);
            let radial = (middle - vec3(-0.759, 0.03, 0.)).normalize();
            panel(
                &mut shape,
                middle + radial * 0.008,
                span * 0.095,
                Vec3::X * 0.113,
                0xffdf73,
            );
        }
    }
    for side in SIDES {
        let point = |length, height, width| vec3(length, height, side * width);
        let eye = point(-1.062, 0.072, 0.498);
        let tangent = point(1., 0., 0.227);
        let outward = point(-0.227, 0., 1.);
        let oval = |angle: f32| (tangent * angle.sin() + Vec3::Y * angle.cos()) * 0.093;
        for index in 0..8 {
            let first = oval(index as f32 * TAU / 8.);
            let next = oval((index + 1) as f32 * TAU / 8.);
            shape.quad(
                eye + first,
                eye + next,
                eye + next * 0.786,
                eye + first * 0.786,
                GOLD,
            );
            shape.tri(
                eye + first * 0.786,
                eye + next * 0.786,
                eye + outward * 0.017,
                0x0e1c41,
            );
        }
        panel(
            &mut shape,
            eye + point(-0.019, 0.027, 0.018),
            tangent * 0.043,
            Vec3::Y * 0.05,
            0xffffff,
        );
        let seam = if side > 0. { 3 } else { 7 };
        for section in 0..4 {
            let start = skin(section, seam) + point(0., 0., 0.009);
            let end = skin(section + 1, seam) + point(0., 0., 0.009);
            panel(
                &mut shape,
                (start + end) * 0.5,
                end - start,
                Vec3::Y * 0.019,
                0xf5ab3a,
            );
        }
        flipper(
            &mut shape,
            [
                point(-0.611, -0.064, 0.46),
                point(-0.522, -0.238, 0.832),
                point(-0.251, -0.409, 1.065),
                point(0.179, -0.539, 1.213),
                point(0.032, -0.376, 0.846),
                point(-0.227, -0.144, 0.432),
            ],
            point(-0.274, -0.197, 0.832),
            [0x3157a1, GOLD, 0xffde76, 0xf9b742, 0x3578cc, 0x243e87],
        );
        flipper(
            &mut shape,
            [
                point(0.957, -0.008, 0.01),
                point(1.025, 0.219, 0.365),
                point(1.224, 0.335, 0.678),
                point(1.579, 0.504, 0.859),
                point(1.421, 0.28, 0.363),
                point(1.316, 0.142, 0.),
            ],
            point(1.218, 0.29, 0.314),
            [0xf0a741, 0xffdc66, 0xffef8b, 0x4476cb, 0x244384, AZURE],
        );
        let drift = side * 0.1;
        streamer(
            &mut shape,
            &[
                (point(1.04, 0.056, 0.079), Vec3::Y * 0.054),
                (point(1.43, 0.056 + drift, 0.21), point(0., 0.059, 0.035)),
                (point(1.78, 0.03 - drift, 0.36), point(0., 0.032, -0.047)),
                (point(2.13, 0.103 - drift, 0.289), point(0., 0.063, 0.009)),
                (point(2.46, 0.135 + drift, 0.306), point(0., 0.036, 0.046)),
                (point(2.77 + drift, -0.027 + drift, 0.413), Vec3::ZERO),
            ],
            if side > 0. {
                &[0xf49b2d, GOLD, 0xffec76]
            } else {
                &[SCARLET, 0xff712a, GOLD]
            },
        );
    }
    let patch = |length, width| vec3(length, -0.551 + width * 0.319, width);
    shape.quad(
        patch(-0.654, 0.165),
        patch(-0.493, 0.038),
        patch(-0.31, 0.168),
        patch(-0.439, 0.302),
        0xebaf62,
    );
    for length in [-0.531, -0.439] {
        let middle = patch(length, 0.154) - Vec3::Y * 0.005;
        panel(
            &mut shape,
            middle,
            vec3(0.066, 0.027, 0.086),
            Vec3::X * 0.033,
            CANVAS,
        );
    }
    let tip = vec3(0.407, 0.654, 0.);
    let front = vec3(-0.35, 0.396, 0.);
    let rear = vec3(0.276, 0.179, 0.);
    for side in SIDES {
        let joint = vec3(0.105, 0.354, 0.16 * side);
        shape.tri(front, joint, tip, 0x254696);
        shape.tri(joint, rear, tip, 0x4272d0);
        shape.tri(rear, joint, front, 0x284582);
    }
    shape
}

fn crab_bind(shape: &mut Shape, start: usize, joint: usize) {
    for vertex in &mut shape.verts[start..] {
        vertex.rgba[3] = joint as u8;
    }
}

fn crab_claw(shape: &mut Shape, slot: usize, side: f32) {
    use crate::crab;
    let start = shape.verts.len();
    let point = |distance, rise, depth| vec3(side * distance, rise, depth);
    let palm = point(0.467, 0.242, 0.647);
    let wrist = point(0.471, 0.213, 0.319);
    let outline = [
        point(0.416, 0.073, 0.51),
        point(0.558, 0.095, 0.524),
        point(0.663, 0.223, 0.506),
        point(0.639, 0.414, 0.481),
        point(0.528, 0.537, 0.517),
        point(0.391, 0.549, 0.602),
        point(0.492, 0.433, 0.598),
        shape.joints[crab::PINCER + slot],
        point(0.305, 0.436, 0.609),
        point(0.248, 0.271, 0.566),
        point(0.305, 0.136, 0.549),
    ];
    let shell = [
        0xcc391f, 0xed491c, 0xff6222, 0xff8830, 0xff9b40, 0xff7438, 0xae351d, 0xee551c, 0xff8936,
        0xff6a21, 0xe84417,
    ];
    for (index, color) in shell.into_iter().enumerate() {
        let next = (index + 1) % outline.len();
        let first = if index == 5 || index == 8 {
            0xffa14e
        } else {
            color
        };
        let last = if next == 5 || next == 8 {
            0xffa14e
        } else {
            shell[next]
        };
        paint(
            shape,
            [palm, outline[index], outline[next]],
            [0xff6329, first, last],
        );
        paint(
            shape,
            [wrist, outline[next], outline[index]],
            [0x9d2531, last, first],
        );
    }
    shape.tri(
        point(0.552, 0.277, 0.607),
        point(0.506, 0.344, 0.641),
        point(0.569, 0.321, 0.591),
        0xffedb3,
    );
    shape.gem(
        point(0.426, 0.229, 0.233),
        vec3(0.139, 0.112, 0.169),
        5,
        0xaf3619,
    );
    for vertex in &mut shape.verts[start..] {
        let joint = if vertex.pos == outline[8].to_array() {
            crab::PINCER
        } else {
            crab::CLAW
        };
        vertex.rgba[3] = (joint + slot) as u8;
    }
}

fn crab_legs(shape: &mut Shape, slot: usize, side: f32) {
    use crate::crab;
    for index in 0..3 {
        let [hip, knee, toe] = crab::leg(side, index);
        let foot = |color| {
            let mut tint = rgb(color);
            tint[3] = (crab::FOOT + slot * 3 + index) as u8;
            tint
        };
        let facets = [
            vec3(0.046 * side, 0.081, 0.),
            vec3(-0.043 * side, -0.06, 0.078),
            vec3(-0.043 * side, -0.06, -0.078),
        ];
        for (corner, offset) in facets.into_iter().enumerate() {
            let next = facets[(corner + 1) % 3];
            let root = rgb(0xde461f);
            let joint = foot(0xde461f);
            shape.face(
                &[hip + offset, hip + next, knee + next, knee + offset],
                &[root, root, joint, joint],
            );
            shape.face(
                &[knee + offset, knee + next, toe],
                &[foot([0xff7022, 0xa83221, 0xf35216][corner])],
            );
        }
    }
}

pub fn crab() -> Shape {
    use crate::crab;
    let mut shape = Shape {
        joints: crab::pivots(),
        ..Shape::default()
    };
    for index in 0..8 {
        let point = |corner, rise, width, depth| {
            vec3(0., rise, 0.065) + spoke(corner, 8, Vec3::Y) * vec3(width, 0., depth)
        };
        let lower = |corner| point(corner, 0.177, 0.437, 0.438);
        let upper = |corner| point(corner, 0.477, 0.398, 0.374);
        let next = (index + 1) % 8;
        shape.tri(vec3(0., 0.111, 0.), lower(next), lower(index), 0xeb912e);
        paint(
            &mut shape,
            [lower(index), lower(next), upper(next), upper(index)],
            [0xffdda0, 0xffe6a8, 0xffc16a, 0xffc16a],
        );
        shape.tri(upper(index), upper(next), vec3(0., 0.57, 0.), 0xffecad);
    }
    let stone = [
        0x948d91, 0xb4a5a3, 0xbfb1a2, 0x887f8b, 0xa79890, 0xb8aeaa, 0x89848d, 0xafa1a0, 0xd4c3ab,
        0xa69b96,
    ];
    let shell = |index: usize| {
        let angle = TAU * index as f32 / 10.;
        let radial = vec3(angle.sin(), 0., angle.cos());
        let edge = [
            0.516, 0.458, 0.354, 0.316, 0.366, 0.336, 0.327, 0.313, 0.369, 0.454,
        ][index];
        let crown = [
            0.846, 0.798, 0.853, 0.804, 0.761, 0.823, 0.873, 0.815, 0.751, 0.807,
        ][index];
        let foot = vec3(0., edge, -0.046);
        [
            foot + radial * vec3(0.48, 0., 0.432),
            foot + radial * vec3(0.625, 0., 0.523) + Vec3::Y * 0.107,
            vec3(-0.049, crown, -0.062) + radial * vec3(0.358, 0., 0.31),
        ]
    };
    for (index, color) in stone.into_iter().enumerate() {
        let [lower, edge, top] = shell(index);
        let [bottom, rim, crown] = shell((index + 1) % 10);
        shape.tri(lower, bottom, vec3(0., 0.294, 0.), 0x534657);
        shape.quad(lower, bottom, rim, edge, 0x716574);
        let light = if index % 3 == 0 { 0xffe7c8 } else { 0xdbc3b3 };
        paint(&mut shape, [edge, rim, top], [color, 0x897a83, light]);
        paint(&mut shape, [top, rim, crown], [light, color, 0xbaad98]);
        paint(
            &mut shape,
            [top, crown, vec3(-0.087, 0.915, -0.076)],
            [light, 0xcabaac, 0xcaba8e],
        );
    }
    for (slot, side) in SIDES.into_iter().enumerate() {
        crab_legs(&mut shape, slot, side);
        crab_claw(&mut shape, slot, side);
        let first_eye = shape.verts.len();
        let eye = shape.joints[crab::EYE + slot];
        let outline = |index: usize| {
            let angle = TAU * index as f32 / 8.;
            eye + vec3(
                angle.sin() * 0.057,
                angle.cos() * 0.092,
                -angle.cos() * 0.018,
            )
        };
        for index in 0..8 {
            let start = outline(index);
            let end = outline((index + 1) % 8);
            paint(
                &mut shape,
                [start, end, eye + Vec3::Z * 0.025],
                [0x29172c, 0x171b27, 0x1e2533],
            );
            shape.tri(end, start, eye - Vec3::Z * 0.038, 0x311b27);
        }
        panel(
            &mut shape,
            eye + vec3(-0.012, 0.031, 0.023),
            Vec3::X * 0.041,
            Vec3::Y * 0.045,
            0xffffff,
        );
        crab_bind(&mut shape, first_eye, crab::EYE + slot);
        panel(
            &mut shape,
            vec3(0.209 * side, 0.279, 0.414),
            vec3(side * 0.06, 0., -0.054),
            Vec3::Y * 0.029,
            0xfa784a,
        );
        let mouth = shape.verts.len();
        shape.tri(
            shape.joints[crab::MOUTH],
            vec3(0., 0.215, 0.469),
            vec3(0.044 * side, 0.256, 0.459),
            0x642f2d,
        );
        crab_bind(&mut shape, mouth, crab::MOUTH);
    }
    for (center, scale, color) in [
        (vec3(0.068, 0.879, 0.), 0.24, 0x8eba27),
        (vec3(0.197, 0.841, 0.105), 0.144, 0x79a927),
        (vec3(0.285, 0.758, 0.164), 0.079, 0x69952b),
        (vec3(-0.175, 0.843, -0.22), 0.124, 0x7d9d32),
    ] {
        shape.gem(center, vec3(1., 0.49, 0.88) * scale, 5, color);
    }
    let flower = shape.verts.len();
    let bloom = shape.joints[crab::FLOWER];
    for petal in 0..6 {
        let angle = TAU * petal as f32 / 6.;
        let offset = vec3(angle.sin(), angle.cos() * 0.72, -angle.cos() * 0.65);
        let across = vec3(angle.cos(), -angle.sin() * 0.72, angle.sin() * 0.65);
        let tip = bloom + offset * 0.108;
        paint(
            &mut shape,
            [bloom, tip - across * 0.044, tip + across * 0.044],
            [0xffad17, 0xfffae7, 0xffebbb],
        );
    }
    crab_bind(&mut shape, flower, crab::FLOWER);
    shape
}

fn crown(shape: &mut Shape, center: Vec3, radii: Vec3, leaf: u32, sun: u32) {
    let point = |corner: usize, upper: bool| {
        let angle = PI * corner as f32 * 0.5 + center.x * 1.317;
        let roll = if upper { angle + 0.712 } else { angle };
        let reach = if upper { 0.612 } else { 1. };
        let height = if upper {
            [1., 0.671, 0.821, 0.574]
        } else {
            [-0.295, -0.132, 0.038, -0.147]
        };
        center
            + radii
                * vec3(
                    roll.sin() * reach + height[corner] * 0.196,
                    height[corner],
                    roll.cos() * reach,
                )
    };
    paint(
        shape,
        [
            point(0, true),
            point(1, true),
            point(2, true),
            point(3, true),
        ],
        [sun, leaf, sun, leaf],
    );
    let base = center + radii * vec3(-0.142, -0.775, -0.181);
    for index in 0..4 {
        let next = (index + 1) % 4;
        let outer = point(index, false);
        let rim = point(next, false);
        let crest = point(index, true);
        let shade = if index % 2 == 0 { 0x218257 } else { 0x338533 };
        paint(shape, [outer, rim, crest], [shade, leaf, sun]);
        paint(shape, [rim, point(next, true), crest], [leaf, leaf, sun]);
        paint(shape, [rim, outer, base], [shade, leaf, 0x0f4e46]);
    }
}

pub fn tree() -> Shape {
    let mut shape = Shape::default();
    let shadow =
        |corner| vec3(0.282, 0.019, 0.) + spoke(corner, 6, Vec3::Y) * vec3(1.36, 0., 1.062);
    for corner in 1..5 {
        shape.tri(shadow(0), shadow(corner), shadow(corner + 1), 0x397349);
    }
    let bends = [
        (vec3(0., 0., 0.), 0.593),
        (vec3(0.312, 1.246, -0.103), 0.357),
        (vec3(1.309, 2.269, 0.107), 0.286),
        (vec3(1.413, 4.231, -0.149), 0.093),
    ];
    for index in 0..3 {
        let edge = spoke(index, 3, Vec3::Y);
        let next = spoke((index + 1) % 3, 3, Vec3::Y);
        for pair in bends.windows(2) {
            let (foot, start) = pair[0];
            let (top, end) = pair[1];
            paint(
                &mut shape,
                [
                    foot + edge * start,
                    foot + next * start,
                    top + next * end,
                    top + edge * end,
                ],
                [0x643428, 0x935433, 0xb16c36, 0x583535],
            );
        }
    }
    for (joint, end) in [
        (vec3(0.504, 1.435, -0.085), vec3(-0.661, 2.95, 0.071)),
        (vec3(1.211, 2.214, 0.097), vec3(3.259, 3.13, -0.316)),
        (vec3(1.181, 2.247, 0.105), vec3(1.08, 3.537, 1.269)),
    ] {
        let axis = (end - joint).normalize();
        let right = axis.any_orthonormal_vector();
        let up = right.cross(axis);
        let corners = [right, up * 0.866 - right * 0.5, -up * 0.866 - right * 0.5];
        for (index, offset) in corners.into_iter().enumerate() {
            paint(
                &mut shape,
                [
                    joint + offset * 0.217,
                    joint + corners[(index + 1) % 3] * 0.217,
                    end,
                ],
                [0x673629, 0xa6653d, 0x4d332c],
            );
        }
    }
    for (center, radii, leaf, sun) in [
        (
            vec3(-0.403, 2.818, -0.043),
            vec3(1.615, 0.981, 1.336),
            0x55a438,
            0xbdde43,
        ),
        (
            vec3(1.552, 3.394, -0.843),
            vec3(2.258, 1.114, 1.779),
            0x479633,
            0xabcf27,
        ),
        (
            vec3(1.045, 3.376, 1.016),
            vec3(1.877, 0.929, 1.284),
            0x468c35,
            0x98c933,
        ),
        (
            vec3(3.018, 3.082, -0.013),
            vec3(1.419, 0.857, 1.331),
            0x6ea62c,
            0xcddd44,
        ),
        (
            vec3(1.355, 4.202, -0.018),
            vec3(2.158, 0.943, 1.591),
            0x92bd23,
            0xe3e952,
        ),
    ] {
        crown(&mut shape, center, radii, leaf, sun);
    }
    for (origin, sign) in [
        (vec3(-1.34, 2.971, 0.412), -1.),
        (vec3(2.945, 3.375, 0.635), 1.),
        (vec3(0.152, 4.37, 0.734), -1.),
    ] {
        for index in 0..3 {
            let root = origin + vec3(0.133 * index as f32, 0., 0.);
            let tip = root
                + vec3(
                    sign * (0.383 + 0.081 * index as f32),
                    0.313 - 0.224 * index as f32,
                    0.154,
                );
            paint(
                &mut shape,
                [root - Vec3::Y * 0.148, tip, root + Vec3::Y * 0.162],
                [0x488d37, 0xb4dc2b, 0x7db025],
            );
        }
    }
    shape
}

pub fn boat() -> Shape {
    let mut shape = Shape::default();
    let stations: [(f32, f32, f32); 5] = [
        (-2.673, 0., 1.369),
        (-1.273, 0.766, 0.948),
        (0.323, 0.96, 0.817),
        (1.658, 0.749, 0.957),
        (2.398, 0.403, 1.236),
    ];
    let hull = |index: usize| {
        let (length, width, top) = stations[index.min(9 - index)];
        let side: f32 = if index <= 4 { 1. } else { -1. };
        let point = |scale, depth| vec3(length * scale, depth, width * scale * side);
        [
            point(0.67, -0.308),
            point(0.979, top - 0.173),
            point(1., top),
        ]
    };
    for index in 0..9 {
        let [keel, line, rail] = hull(index);
        let [bottom, stripe, edge] = hull((index + 1) % 9);
        paint(
            &mut shape,
            [keel, bottom, stripe, line],
            [0x1d2637, 0x2f2530, 0xa05a37, 0x984122],
        );
        paint(
            &mut shape,
            [line, stripe, edge, rail],
            [0xcd7b34, 0xbf642a, 0xffeb99, 0xffde88],
        );
        paint(
            &mut shape,
            [rail, edge, Vec3::Y * 0.78],
            [0x704030, 0x884930, 0xf59842],
        );
    }
    let mast = |height| vec3(-0.371, height, 0.);
    for corner in 0..3 {
        let edge = spoke(corner, 3, Vec3::Y);
        let next = spoke((corner + 1) % 3, 3, Vec3::Y);
        paint(
            &mut shape,
            [
                mast(0.771) + edge * 0.101,
                mast(0.771) + next * 0.101,
                mast(6.178) + next * 0.049,
                mast(6.178) + edge * 0.049,
            ],
            [0x542721, 0xba6933, 0xeda64c, 0x8a401e],
        );
    }
    let boom = vec3(2.198, 1.711, 0.);
    wash(
        &mut shape,
        (mast(1.502) + boom) * 0.5,
        boom - mast(1.502),
        Vec3::Y * 0.103,
        0x6b3120,
        0xe69437,
    );
    let prow = hull(0)[2];
    let aft = vec3(2.398, 1.236, 0.);
    let gaff = vec3(0.678, 5.676, 0.);
    for (start, end) in [(prow, mast(5.807)), (aft, gaff)] {
        panel(
            &mut shape,
            (start + end) * 0.5,
            Vec3::X * 0.041,
            end - start,
            0x804225,
        );
    }
    panel(
        &mut shape,
        (mast(5.314) + gaff) * 0.5,
        gaff - mast(5.314),
        Vec3::Y * 0.081,
        OAK,
    );
    let sailcloth = |row: usize, column: usize| {
        let rise = [1.569, 1.84, 2.027, 3.638, 5.308][row];
        let reach = [2.414, 2.493, 2.548, 2.22, 0.983][row];
        let fullness = [0.095, 0.238, 0.345, 0.637, 0.033][row];
        let width = column as f32 * 0.5;
        mast(rise)
            + vec3(
                0.058 + reach * width,
                (0.21 + row as f32 * 0.036) * width,
                if column == 1 { fullness } else { 0. },
            )
    };
    for (row, (low, high)) in [
        (0x164488, 0x208fbd),
        (0xcf7630, 0xffda6d),
        (0xf8cb8a, 0xfffbeb),
        (0xfffbeb, 0xffdd99),
    ]
    .into_iter()
    .enumerate()
    {
        for outer in [0, 2] {
            paint(
                &mut shape,
                [
                    sailcloth(row, outer),
                    sailcloth(row, 1),
                    sailcloth(row + 1, 1),
                    sailcloth(row + 1, outer),
                ],
                [low, low, high, high],
            );
        }
    }
    for outer in [0, 2] {
        let seam = sailcloth(3, 1);
        let emblem = |offset: f32, rise: f32| {
            seam.lerp(sailcloth(3, outer), offset)
                + (sailcloth(4, 1) - seam) * rise
                + Vec3::Z * 0.021
        };
        let tail = emblem(0., 0.102);
        let notch = emblem(0., 0.237);
        let fork = emblem(0.334, 0.389);
        let edge = emblem(0.354, 0.196);
        paint(
            &mut shape,
            [tail, edge, fork, notch],
            [0x245a87, 0x1252ae, 0x2796d1, AZURE],
        );
        paint(
            &mut shape,
            [edge, emblem(0.598, 0.461), fork],
            [0x1252ae, 0x1d82bf, 0x2796d1],
        );
        shape.tri(emblem(0., 0.), emblem(0.112, 0.165), tail, 0x245a87);
    }
    for (index, color) in [0xe6342c, 0xffdf77, AZURE, SCARLET].into_iter().enumerate() {
        let span = mast(5.807) - prow;
        let start = prow + span * (0.532 + index as f32 * 0.099);
        let end = start + span * 0.091;
        paint(
            &mut shape,
            [start, end, start + vec3(-0.244, 0.041, 0.027)],
            [color, color, 0xffb953],
        );
    }
    let bow = vec3(-2.443, 1.504, 0.013);
    let tip = vec3(-0.404, 5.468, 0.);
    let tack = vec3(-0.722, 1.854, 0.);
    for (start, end) in [(prow, bow), (tack, mast(1.62))] {
        panel(
            &mut shape,
            (start + end) * 0.5,
            end - start,
            Vec3::Y * 0.038,
            OAK,
        );
    }
    let swell = vec3(-1.235, 2.986, 0.462);
    let curve = vec3(-1.589, 1.517, 0.282);
    paint(
        &mut shape,
        [bow, curve, swell],
        [0xf59d52, 0xffe9bf, 0xfffded],
    );
    paint(
        &mut shape,
        [curve, tack, swell],
        [0xffe9bf, 0xf5be75, 0xfffded],
    );
    paint(
        &mut shape,
        [tack, tip, swell],
        [0xeeb26a, 0xffe8b4, 0xfffdf2],
    );
    paint(
        &mut shape,
        [tip, bow, swell],
        [0xffebb5, 0xffbd79, 0xffffff],
    );
    streamer(
        &mut shape,
        &[
            (mast(5.916), Vec3::Y * 0.249),
            (vec3(0.176, 6.053, 0.114), Vec3::Y * 0.217),
            (vec3(0.589, 6.017, -0.077), Vec3::Y * 0.158),
            (vec3(1.098, 5.913, 0.072), Vec3::Y * 0.124),
            (vec3(1.662, 6.102, 0.141), Vec3::ZERO),
        ],
        &[0xc82524, SCARLET, 0xff6f30, 0xde321a],
    );
    for side in SIDES {
        let outer = vec3(0.489, 0.958, 0.708 * side);
        let inner = vec3(-0.984, 0.959, 0.708 * side);
        wash(
            &mut shape,
            (outer + inner) * 0.5,
            outer - inner,
            Vec3::Y * 0.224,
            0x572e23,
            0xc57234,
        );
        panel(
            &mut shape,
            outer + vec3(0., -0.022, 0.02 * side),
            Vec3::X * 0.086,
            Vec3::Y * 0.352,
            TIMBER,
        );
    }
    shape
}
