use crate::mesh::Shape;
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

fn panel(shape: &mut Shape, center: Vec3, across: Vec3, up: Vec3, color: u32) {
    let left = center - across * 0.5;
    let right = center + across * 0.5;
    let rise = up * 0.5;
    shape.quad(left - rise, right - rise, right + rise, left + rise, color);
}

fn window(shape: &mut Shape, center: Vec3, normal: Vec3) {
    let across = Vec3::Y.cross(normal);
    let mut pane = |offset, height, depth, width, size, color| {
        panel(
            shape,
            center + normal * depth + across * offset + Vec3::Y * height,
            across * width,
            Vec3::Y * size,
            color,
        );
    };
    pane(0., 0., 0.012, 0.77, 1.18, 0xe4a15e);
    pane(0., 0., 0.025, 0.58, 1.01, 0x194456);
    pane(0., 0.19, 0.038, 0.58, 0.055, CANVAS);
    pane(0., -0.56, 0.05, 1.32, 0.11, 0xfff9e8);
    for side in SIDES {
        pane(0.482 * side, 0., 0.045, 0.29, 1.07, 0x168582);
        if normal == Vec3::Z {
            pane(0.482 * side, 0.39, 0.055, 0.29, 0.08, 0x59beb0);
        }
    }
}

pub fn house() -> Shape {
    let mut shape = Shape::default();
    shape.block(vec3(0., 1.48, 0.), vec3(4., 2.96, 3.72), 0xffe2a4);
    for side in SIDES {
        let outward = Vec3::Z * side;
        let end = Vec3::X * side;
        panel(
            &mut shape,
            outward * 1.87 + Vec3::Y * 0.16,
            end * 4.,
            Vec3::Y * 0.32,
            0xe1ae75,
        );
        panel(
            &mut shape,
            end * 2.01 + Vec3::Y * 0.16,
            -outward * 3.72,
            Vec3::Y * 0.32,
            0xe1ae75,
        );
        window(&mut shape, end * 2. + Vec3::Y * 1.63, end);
        window(&mut shape, vec3(side * 1.27, 1.57, 1.86), Vec3::Z);
        shape.tri(
            end * 2. + outward * 1.86 + Vec3::Y * 2.96,
            end * 2. - outward * 1.86 + Vec3::Y * 2.96,
            end * 2. + Vec3::Y * 4.26,
            0xffefc7,
        );
        panel(
            &mut shape,
            end * 2.015 + Vec3::Y * 3.39,
            -outward * 0.32,
            Vec3::Y * 0.49,
            0x416268,
        );
        let eave = outward * 2.14 + Vec3::Y * 2.84;
        let ridge = Vec3::Y * 4.33;
        let span = end * 4.54;
        panel(
            &mut shape,
            eave - Vec3::Y * 0.095,
            span,
            Vec3::Y * 0.19,
            TIMBER,
        );
        panel(
            &mut shape,
            (ridge + eave) * 0.5,
            span,
            ridge - eave,
            0xde5732,
        );
        for course in 1..4 {
            let edge = eave.lerp(ridge, course as f32 * 0.243);
            panel(
                &mut shape,
                edge + Vec3::Y * 0.016,
                span,
                (ridge - eave) * 0.048,
                0xf98043,
            );
        }
        for direction in SIDES {
            let fascia = direction * span * 0.5;
            panel(
                &mut shape,
                (eave + ridge) * 0.5 + fascia - Vec3::Y * 0.095,
                (ridge - eave) * direction,
                Vec3::Y * 0.19,
                0x9e4630,
            );
        }
    }
    window(&mut shape, vec3(0., 1.65, -1.86), -Vec3::Z);
    for side in SIDES {
        panel(
            &mut shape,
            vec3(0., 4.349, 0.067 * side),
            Vec3::X * 4.6 * side,
            vec3(0., 0.15, -0.134 * side),
            0xf8854a,
        );
    }
    shape.block(vec3(1.39, 4.18, -0.78), vec3(0.52, 1.41, 0.54), 0xffefbc);
    shape.block(vec3(1.39, 4.93, -0.78), vec3(0.67, 0.17, 0.67), 0xb7472f);
    panel(
        &mut shape,
        vec3(0., 1.06, 1.89),
        Vec3::X * 1.14,
        Vec3::Y * 2.12,
        0xba7344,
    );
    panel(
        &mut shape,
        vec3(0., 0.98, 1.91),
        Vec3::X * 0.95,
        Vec3::Y * 1.96,
        0x136968,
    );
    panel(
        &mut shape,
        vec3(0., 1.67, 1.93),
        Vec3::X * 0.68,
        Vec3::Y * 0.38,
        0x183c50,
    );
    panel(
        &mut shape,
        vec3(0.31, 0.94, 1.94),
        Vec3::X * 0.12,
        Vec3::Y * 0.16,
        GOLD,
    );
    panel(
        &mut shape,
        vec3(0., 2.32, 2.11),
        Vec3::X * 1.44,
        vec3(0., 0.36, -0.55),
        0xe86032,
    );
    panel(
        &mut shape,
        vec3(0., 2.08, 2.385),
        Vec3::X * 1.44,
        Vec3::Y * 0.12,
        0xaa432f,
    );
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
    profile: &[(f32, f32, u32)],
) {
    for index in 0..sides {
        let left = spoke(index, sides, axis);
        let right = spoke((index + 1) % sides, sides, axis);
        let (mut height, mut radius) = start;
        for &(next, extent, color) in profile {
            let base = axis * height;
            let top = axis * next;
            if extent == 0. {
                shape.tri(base + left * radius, base + right * radius, top, color);
            } else if radius == 0. {
                shape.tri(base, top + right * extent, top + left * extent, color);
            } else {
                shape.quad(
                    base + left * radius,
                    base + right * radius,
                    top + right * extent,
                    top + left * extent,
                    color,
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
            (0.47, 3., 0xd5bf9e),
            (0.59, 2.9, 0xffe4b1),
            (8.02, 2.27, 0xffefd1),
            (7.97, 2.7, TIMBER),
            (8.16, 2.7, 0x9f4232),
            (8.74, 1.95, 0xe35a32),
            (8.83, 2.07, 0x9c392b),
            (9.49, 1.24, 0xf5753c),
            (9.57, 1.35, 0xb7462c),
            (10.84, 0., 0xdf4b31),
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
            (3.37, 3.27, 0x703d30),
            (3.58, 3.27, 0x925036),
            (3.58, 2.59, 0xdb9457),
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
        if last == Vec3::ZERO {
            shape.tri(start - first, end, start + first, color);
        } else {
            shape.quad(start - first, end - last, end + last, start + first, color);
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
        shape.quad(
            point(1.28, -width(1.28), 0.044),
            point(1.28, width(1.28), 0.044),
            point(5.28, width(5.28), 0.044),
            point(5.28, -width(5.28), 0.044),
            CANVAS,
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
            (-1.24, 0.42, 0x613930),
            (0.18, 0.55, TIMBER),
            (0.29, 0.44, GOLD),
            (0.46, 0.32, AZURE),
            (0.54, 0., GOLD),
        ],
    );
    shape
}

pub fn wheel() -> Shape {
    let mut shape = Shape::default();
    for blade in 0..5 {
        let angle = TAU * blade as f32 / 5.;
        let along = vec3(-angle.sin(), angle.cos(), 0.);
        let across = along.cross(Vec3::Z);
        let point = |radius, offset, depth| along * radius + across * offset + Vec3::Z * depth;
        let root = point(0.045, 0., 0.);
        let peak = point(0.735, -0.25, 0.);
        let crease = point(0.54, 0.026, 0.108);
        let corner = point(0.692, 0.245, -0.035);
        let hem = point(0.3, 0.195, -0.075);
        shape.tri(root, crease, peak, CANVAS);
        shape.tri(peak, crease, corner, 0xffffff);
        shape.quad(root, hem, corner, crease, 0x48c2f4);
        shape.tri(root, peak, point(0.41, -0.274, -0.086), AZURE);
        shape.tri(peak, corner, point(0.768, 0.045, -0.045), GOLD);
    }
    turned(
        &mut shape,
        Vec3::Z,
        6,
        (-0.12, 0.),
        &[
            (-0.12, 0.146, AZURE),
            (0.072, 0.146, AZURE),
            (0.145, 0.091, GOLD),
            (0.167, 0., 0xffeb81),
        ],
    );
    for side in SIDES {
        streamer(
            &mut shape,
            &[
                (vec3(0., 0., 0.093), Vec3::X * 0.075),
                (vec3(side * 0.1, -0.26, 0.143), vec3(0.085, 0., 0.03)),
                (vec3(side * 0.12 + 0.12, -0.46, 0.196), vec3(0.06, 0.03, 0.)),
                (
                    vec3(side * 0.16 + 0.2, -0.56, 0.129),
                    vec3(0.048, 0.04, 0.01),
                ),
                (vec3(side * 0.12 + 0.22, -0.686, 0.114), Vec3::ZERO),
            ],
            &[0x2268db, 0x39beff, AZURE],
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
            (-1.076, 0.467, 0x66322b),
            (-1.076, 0.55, 0xffb833),
            (-1.007, 0.545, 0xffdf6b),
            (-0.939, 0.46, BRASS),
            (-0.847, 0.414, 0xffce49),
            (-0.808, 0.4, 0x9f501f),
            (-0.39, 0.34, 0xf8a52a),
            (-0.353, 0.358, 0x9e471d),
            (-0.289, 0.337, 0xffdf62),
            (-0.161, 0., GOLD),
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
            shape.quad(
                start(inner, front),
                start(outer, front),
                end(outer, front),
                end(inner, front),
                shade,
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
        shape.quad(
            start - half,
            start + half,
            end + half,
            end - half,
            cloth[index],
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
            shape.quad(
                skin(section, index),
                skin(section, next),
                skin(section + 1, next),
                skin(section + 1, index),
                color,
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

fn crab_claw(shape: &mut Shape, side: f32) {
    let point = |distance, rise, depth| vec3(side * distance, rise, depth);
    let palm = point(0.456, 0.203, 0.634);
    let wrist = point(0.478, 0.235, 0.303);
    let outline = [
        point(0.419, 0.067, 0.51),
        point(0.554, 0.088, 0.519),
        point(0.648, 0.216, 0.484),
        point(0.633, 0.389, 0.463),
        point(0.537, 0.507, 0.471),
        point(0.468, 0.528, 0.509),
        point(0.512, 0.384, 0.571),
        point(0.45, 0.302, 0.571),
        point(0.331, 0.412, 0.564),
        point(0.266, 0.291, 0.577),
        point(0.282, 0.155, 0.566),
    ];
    let shell = [
        0xcc391f, 0xed491c, 0xff6222, 0xff8830, 0xff9b40, 0xff7438, 0xae351d, 0xee551c, 0xff8936,
        0xff6a21, 0xe84417,
    ];
    for (index, color) in shell.into_iter().enumerate() {
        let next = (index + 1) % outline.len();
        shape.tri(palm, outline[index], outline[next], color);
        shape.tri(wrist, outline[next], outline[index], 0xd43c19);
    }
    shape.gem(
        point(0.426, 0.229, 0.233),
        vec3(0.139, 0.112, 0.169),
        5,
        0xaf3619,
    );
}

fn crab_legs(shape: &mut Shape, side: f32) {
    for index in 0..3 {
        let reach = [0.647, 0.733, 0.624][index];
        let depth = 0.204 - 0.243 * index as f32;
        let hip = vec3(0.283 * side, 0.236, depth * 0.53);
        let knee = vec3((reach - 0.087) * side, 0.271, depth);
        let toe = vec3(reach * side, 0., depth * 1.436);
        let facets = [
            vec3(0.046 * side, 0.081, 0.),
            vec3(-0.043 * side, -0.06, 0.078),
            vec3(-0.043 * side, -0.06, -0.078),
        ];
        for (corner, offset) in facets.into_iter().enumerate() {
            let next = facets[(corner + 1) % 3];
            shape.quad(
                hip + offset,
                hip + next,
                knee + next,
                knee + offset,
                0xde461f,
            );
            shape.tri(
                knee + offset,
                knee + next,
                toe,
                [0xff7022, 0xa83221, 0xf35216][corner],
            );
        }
    }
}

pub fn crab() -> Shape {
    let mut shape = Shape::default();
    for index in 0..8 {
        let point = |corner, rise, width, depth| {
            vec3(0., rise, 0.065) + spoke(corner, 8, Vec3::Y) * vec3(width, 0., depth)
        };
        let lower = |corner| point(corner, 0.177, 0.437, 0.438);
        let upper = |corner| point(corner, 0.477, 0.398, 0.374);
        let next = (index + 1) % 8;
        shape.tri(vec3(0., 0.111, 0.), lower(next), lower(index), 0xeb912e);
        shape.quad(
            lower(index),
            lower(next),
            upper(next),
            upper(index),
            0xffda89,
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
        shape.tri(edge, rim, top, color);
        shape.tri(
            top,
            rim,
            crown,
            if index % 3 == 0 { 0xc5b4a6 } else { color },
        );
        shape.tri(top, crown, vec3(-0.087, 0.932, -0.076), 0xcabda4);
    }
    for side in SIDES {
        crab_legs(&mut shape, side);
        crab_claw(&mut shape, side);
        let eye = vec3(side * 0.125, 0.351, 0.448);
        let outline = |index: usize| {
            let angle = TAU * index as f32 / 8.;
            eye + vec3(
                angle.sin() * 0.053,
                angle.cos() * 0.092,
                -angle.cos() * 0.018,
            )
        };
        for index in 0..8 {
            let start = outline(index);
            let end = outline((index + 1) % 8);
            shape.tri(start, end, eye + Vec3::Z * 0.025, 0x211b32);
            shape.tri(end, start, eye - Vec3::Z * 0.038, 0x311b27);
        }
        panel(
            &mut shape,
            eye + vec3(-0.011, 0.031, 0.023),
            Vec3::X * 0.032,
            Vec3::Y * 0.038,
            0xffffff,
        );
        panel(
            &mut shape,
            vec3(0.209 * side, 0.279, 0.414),
            vec3(side * 0.06, 0., -0.054),
            Vec3::Y * 0.029,
            0xfa784a,
        );
        shape.tri(
            vec3(0., 0.237, 0.463),
            vec3(0., 0.215, 0.469),
            vec3(0.044 * side, 0.256, 0.459),
            0x642f2d,
        );
    }
    for (center, scale, color) in [
        (vec3(0.068, 0.879, 0.), 0.24, 0xaabd2c),
        (vec3(0.197, 0.841, 0.105), 0.144, 0x91ac22),
        (vec3(0.285, 0.758, 0.164), 0.079, 0x79902b),
        (vec3(-0.175, 0.843, -0.22), 0.124, 0x7d9d32),
    ] {
        shape.gem(center, vec3(1., 0.49, 0.88) * scale, 5, color);
    }
    shape
}

pub fn tree() -> Shape {
    let mut shape = Shape::default();
    let shadow = |corner| vec3(0.282, 0.019, 0.) + spoke(corner, 8, Vec3::Y) * vec3(1.32, 0., 0.86);
    for corner in 1..7 {
        shape.tri(shadow(0), shadow(corner), shadow(corner + 1), 0x397349);
    }
    let bends = [
        (vec3(0., 0., 0.), 0.526),
        (vec3(0.305, 1.395, -0.154), 0.3),
        (vec3(1.362, 2.363, 0.143), 0.224),
        (vec3(1.534, 4.145, -0.156), 0.076),
    ];
    for index in 0..4 {
        let edge = spoke(index, 4, Vec3::Y);
        let next = spoke((index + 1) % 4, 4, Vec3::Y);
        for pair in bends.windows(2) {
            let (foot, start) = pair[0];
            let (top, end) = pair[1];
            shape.quad(
                foot + edge * start,
                foot + next * start,
                top + next * end,
                top + edge * end,
                [0x975533, 0x6d4033, 0x503333, 0xb57041][index],
            );
        }
    }
    for (joint, end) in [
        (vec3(0.51, 1.566, -0.086), vec3(-0.758, 2.942, 0.079)),
        (vec3(1.206, 2.32, 0.071), vec3(3.128, 3.211, -0.294)),
        (vec3(1.19, 2.279, 0.097), vec3(1.081, 3.477, 1.276)),
    ] {
        let right = (end - joint).normalize().any_orthonormal_vector();
        let up = right.cross((end - joint).normalize());
        let corners = [right, up, -right, -up];
        for (index, offset) in corners.into_iter().enumerate() {
            shape.tri(
                joint + offset * 0.213,
                joint + corners[(index + 1) % 4] * 0.213,
                end,
                0x704232,
            );
        }
    }
    shape.gem(
        vec3(0.112, 3.374, 0.7),
        vec3(0.94, 0.672, 0.952),
        4,
        0x8cc129,
    );
    for (center, radii, top, bottom) in [
        (
            vec3(-0.443, 2.865, 0.092),
            vec3(1.51, 0.841, 1.125),
            0x76ae26,
            0x176447,
        ),
        (
            vec3(1.789, 3.376, -0.68),
            vec3(2.036, 1.282, 1.482),
            0x81c031,
            0x1c6b45,
        ),
        (
            vec3(1.046, 3.326, 1.06),
            vec3(1.554, 0.99, 1.117),
            0x5f9f26,
            0x126344,
        ),
        (
            vec3(3.174, 3.152, -0.221),
            vec3(1.181, 0.821, 1.247),
            0xb7d633,
            0x388630,
        ),
        (
            vec3(0.446, 3.959, -0.207),
            vec3(1.326, 0.862, 1.34),
            0xb6d324,
            0x338a39,
        ),
        (
            vec3(1.944, 4.287, 0.243),
            vec3(1.739, 0.828, 1.353),
            0xc9df32,
            0x58a72b,
        ),
    ] {
        let rim = |corner: usize| {
            let angle = TAU * corner as f32 / 5. + center.x;
            center + radii * vec3(angle.sin(), angle.cos() * 0.171, angle.cos())
        };
        let peak = center + radii * vec3(0.239, 1., -0.108);
        let base = center + radii * vec3(-0.252, -0.636, 0.053);
        for corner in 0..5 {
            let next = (corner + 1) % 5;
            shape.tri(rim(corner), rim(next), peak, top);
            shape.tri(rim(next), rim(corner), base, bottom);
        }
    }
    shape
}

pub fn boat() -> Shape {
    let mut shape = Shape::default();
    let stations: [(f32, f32, f32); 5] = [
        (-2.553, 0., 1.211),
        (-1.336, 0.734, 0.884),
        (0.233, 0.921, 0.836),
        (1.658, 0.713, 0.941),
        (2.345, 0.454, 1.101),
    ];
    let gunwale = |index: usize| {
        let (length, width, top) = stations[index.min(9 - index)];
        let side: f32 = if index <= 4 { 1. } else { -1. };
        let point = |scale, depth| vec3(length * scale, depth, width * scale * side);
        [
            point(0.743, -0.34),
            point(0.961, top - 0.254),
            point(0.992, top - 0.129),
            point(1., top),
        ]
    };
    for index in 0..9 {
        let first = gunwale(index);
        let second = gunwale((index + 1) % 9);
        for (course, color) in [0x743e32, 0x227783, 0xe89b4d].into_iter().enumerate() {
            shape.quad(
                first[course],
                second[course],
                second[course + 1],
                first[course + 1],
                color,
            );
        }
        shape.tri(first[3], second[3], Vec3::Y * 0.779, 0xad633c);
    }
    for index in 1..8 {
        shape.tri(
            gunwale(0)[0],
            gunwale(index + 1)[0],
            gunwale(index)[0],
            0x512732,
        );
    }
    let mast = |height| vec3(-0.421, height, 0.);
    shape.beam(mast(0.718), mast(6.04), 0.112, TIMBER);
    shape.beam(mast(1.56), vec3(2.138, 1.769, 0.), 0.088, OAK);
    let fore = vec3(-2.537, 1.209, 0.);
    let aft = vec3(2.312, 1.089, 0.);
    let gaff = vec3(0.371, 5.656, 0.);
    for (start, end) in [(fore, mast(5.556)), (aft, gaff)] {
        panel(
            &mut shape,
            (start + end) * 0.5,
            Vec3::X * 0.039,
            end - start,
            TIMBER,
        );
    }
    panel(
        &mut shape,
        (mast(5.445) + gaff) * 0.5,
        gaff - mast(5.445),
        Vec3::Y * 0.067,
        OAK,
    );
    let mainsail = |row: usize, column: usize| {
        let rise = [1.655, 1.947, 3.416, 5.439][row];
        let reach = [2.412, 2.451, 2.134, 0.727][row];
        let fullness = [0.089, 0.21, 0.588, 0.053][row];
        let width = column as f32 * 0.5;
        mast(rise)
            + vec3(
                0.061 + reach * width,
                0.207 * width,
                if column == 1 { fullness } else { 0. },
            )
    };
    for (row, color) in [0xf08c38, 0xffecc4, CANVAS].into_iter().enumerate() {
        for column in 0..2 {
            shape.quad(
                mainsail(row, column),
                mainsail(row, column + 1),
                mainsail(row + 1, column + 1),
                mainsail(row + 1, column),
                color,
            );
        }
    }
    let bow = vec3(-2.286, 1.499, 0.046);
    let tip = vec3(-0.465, 5.178, 0.);
    let tack = vec3(-0.697, 1.774, 0.);
    for (start, end) in [(fore, bow), (tack, mast(1.62))] {
        panel(
            &mut shape,
            (start + end) * 0.5,
            end - start,
            Vec3::Y * 0.036,
            OAK,
        );
    }
    let swell = vec3(-1.101, 2.776, 0.378);
    let curve = vec3(-1.489, 1.513, 0.229);
    shape.tri(bow, curve, swell, 0xffefbd);
    shape.tri(curve, tack, swell, CANVAS);
    shape.tri(tack, tip, swell, 0xfff7e4);
    shape.tri(tip, bow, swell, 0xfffefa);
    streamer(
        &mut shape,
        &[
            (mast(5.816), Vec3::Y * 0.222),
            (vec3(0.146, 5.967, 0.135), Vec3::Y * 0.212),
            (vec3(0.727, 5.936, -0.087), Vec3::Y * 0.149),
            (vec3(1.305, 6.029, 0.055), Vec3::ZERO),
        ],
        &[0xc82524, SCARLET, 0xff7730],
    );
    shape
}
