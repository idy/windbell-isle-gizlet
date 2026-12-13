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
    let mut coast = Shape::default();
    for index in 0..9 {
        let angle = seed(index + 22) * TAU;
        let center = ring(angle) * (79. + seed(332 + index) * 35.);
        for stack in 0..3 {
            let amount = seed(index * 3 + stack);
            let top = center
                + ring(angle + FRAC_PI_2) * ((stack as f32 - 1.) * 4.1)
                + Vec3::Y * (2.2 + 5.5 * amount);
            outcrop(&mut coast, top, vec3(4.8, top.y + 0.5, 4.8), 5, stack == 1);
        }
    }
    coast
}
fn shadow(shape: &mut Shape, origin: Vec3, radii: Vec2, core: u32, rim: u32) {
    let center = origin + Vec3::Y * 0.027;
    let edge = |index: usize| center + ring(TAU * index as f32 / 6.) * vec3(radii.x, 0., radii.y);
    for index in 0..6 {
        shape.face(
            &[center, edge(index + 1), edge(index)],
            &[rgb(core), rgb(rim), rgb(rim)],
        );
    }
}

fn copse(shape: &mut Shape, center: Vec3, radius: f32, count: usize) {
    let key = (center.x.abs() * 31. + center.z.abs() * 53.) as usize;
    for index in 0..count {
        let phase = index as f32 * 2.4 + key as f32;
        let scale = radius * (1. - 0.14 * index as f32);
        let origin = center + ring(phase) * radius * (index as f32).sqrt() * 0.71;
        let crown = origin + vec3(0.23, 0.43 + seed(key + index) * 0.31, -0.15) * scale;
        let edge = |side: usize| {
            let angle = TAU * side as f32 / 6. + phase;
            let variation = seed(key + side % 6);
            origin
                + (ring(angle) * vec3(1.16, 0., 0.87) * (0.69 + 0.51 * variation)
                    + Vec3::Y * (0.49 * variation - 0.22))
                    * scale
        };
        let light = [0x9bd332, 0xade83a, 0x80c62e, 0xaadc32][(key + index) % 4];
        for side in 0..6 {
            let left = edge(side);
            let right = edge(side + 1);
            shape.face(
                &[left, crown, right],
                &[rgb(0x368839), rgb(light), rgb(0x6fb032)],
            );
            shape.face(
                &[right, origin + vec3(-0.25, -0.37, -0.36) * scale, left],
                &[rgb(0x34763b), rgb(0x114e43), rgb(0x277842)],
            );
        }
    }
}

fn outcrop(shape: &mut Shape, top: Vec3, size: Vec3, sides: usize, turf: bool) {
    let key = (top.x.abs() * 29. + top.z.abs() * 41. + top.y * 93.) as usize;
    let tilt = ring(seed(key) * TAU);
    let extent = vec3(size.x, 0., size.z);
    let crown = top + tilt * extent * 0.21;
    let relief = (size.y * 0.28).min((size.x + size.z) * 0.2);
    let profile = |side: usize| {
        let step = side % sides;
        let sample = key + step;
        let angle = TAU * (step as f32 + seed(sample + 37) * 0.35) / sides as f32;
        let normal = ring(angle);
        let edge = normal * extent * (0.82 + seed(sample + 83) * 0.3);
        let lip = top + edge * 0.77 - Vec3::Y * relief * (0.18 + seed(sample) * 0.67);
        let split = top + edge - Vec3::Y * relief * (0.88 + seed(sample + 8) * 0.76);
        let toe =
            top + edge * (1.11 + seed(sample + 51) * 0.4) - tilt * extent * 0.37 - Vec3::Y * size.y;
        [lip, split, toe]
    };
    for side in 0..sides {
        let [lip, split, toe] = profile(side);
        let [rim, bend, foot] = profile(side + 1);
        let chalk = [0xdcdadf, 0xb6b5b8, 0xcdc8d0, 0xabb5be, 0xc7c4c9][(side + key) % 5];
        let (high, edge, band) = if turf {
            (0xabdb30, 0x90c637, 0x428339)
        } else {
            (0xdadadc, 0xc8c6c9, chalk)
        };
        shape.face(&[lip, crown, rim], &[rgb(edge), rgb(high), rgb(edge)]);
        if sides <= 4 {
            shape.face(
                &[lip, rim, foot, toe],
                &[rgb(chalk), rgb(chalk), rgb(0x597482), rgb(0x5f7786)],
            );
            continue;
        }
        shape.face(&[lip, rim, split], &[rgb(edge), rgb(edge), rgb(band)]);
        shape.face(
            &[split, rim, bend],
            &[rgb(chalk), rgb(0x99aaa0), rgb(0xb8bfc3)],
        );
        shape.face(
            &[split, bend, foot],
            &[rgb(chalk), rgb(chalk), rgb(0x607589)],
        );
        shape.face(
            &[split, foot, toe],
            &[rgb(0xaeb8ba), rgb(0x617c87), rgb(0x546e84)],
        );
        if top.y - size.y > 3.8 {
            shape.tri(top - Vec3::Y * size.y, foot, toe, 0x536b7a);
        }
    }
}

fn cliff(shape: &mut Shape, slab: &Slab, detail: bool) {
    let center = slab.at;
    let summit = slab.kind == Tile::Tower;
    let landing = slab.kind == Tile::Climb;
    let rock = [0xdcdbe0, 0xa0acb6, 0xc9c5cd, 0xd4d1d6, 0xb4bbc2];
    let half = vec3(slab.size.x, 0., slab.size.y) * 0.5;
    let steps = if detail {
        6
    } else if center.y >= 14. {
        3
    } else {
        2
    };
    let bottom = if summit {
        14.2
    } else if center.y > 14. {
        3.6
    } else {
        -0.6
    };
    let depth = center.y - bottom;
    let outline = |index: usize| {
        let sample = index % (4 * steps);
        let normal = ring((sample / steps) as f32 * FRAC_PI_2);
        let along = normal.cross(Vec3::Y);
        let phase = (sample % steps) as f32 / steps as f32;
        let key = sample + (center.y * 71.) as usize;
        let corner = sample.is_multiple_of(steps);
        let side = normal + along * (2. * phase - 1.);
        let front = side.z > 0.99;
        let sheer = landing || (front && center.z < -60.);
        let spread = if sheer {
            0.
        } else {
            0.15 + 0.31 * seed(key + 27)
        };
        let shoulder = if corner {
            side * half * 0.96
        } else {
            side * half + normal * spread
        };
        let top = center + shoulder;
        let lip = top + side * spread * 0.38 - Vec3::Y * (0.16 + 0.57 * seed(key + 51));
        let belly = if sheer {
            -0.11
        } else {
            seed(key) * 0.89 - 0.28
        };
        let mid = top + side * belly - Vec3::Y * depth * (0.28 + seed(key + 97) * 0.32);
        let flare = if sheer {
            -0.14
        } else if center.z < -60. {
            -0.66 + seed(key + 14)
        } else {
            0.21 + seed(key + 14) * 0.57
        };
        let base = top + side * flare - Vec3::Y * depth;
        [top, lip, mid, base]
    };
    for index in 0..4 * steps {
        let [high, lip, mid, base] = outline(index);
        let [next, edge, split, foot] = outline(index + 1);
        let stone = rock[(index * 3 + 1) % rock.len()];
        let grass = [0x97c942, 0x7fbc39, 0xaed341][index % 3];
        shape.face(
            &[center, next, high],
            &[rgb(0xadda45), rgb(grass), rgb(0x9ec93d)],
        );
        shape.face(
            &[high, next, edge, lip],
            &[rgb(grass), rgb(grass), rgb(0x468440), rgb(0x5b9c38)],
        );
        if center.y >= 14. && index / steps == 1 {
            let start = high.lerp(next, seed(index + 91) * 0.6) + Vec3::Z * 0.09;
            let length = 0.76 + seed(index + 75) * 0.98;
            for strand in 0..3 {
                let root = start - Vec3::X * strand as f32 * 0.27;
                let tip = root + vec3(0.14, -length * (0.42 + seed(index + strand) * 0.57), 0.36);
                shape.face(
                    &[root, root - Vec3::X * 0.36, tip],
                    &[rgb(0x9aca31), rgb(0x539937), rgb(0x227848)],
                );
            }
        }
        if !detail {
            shape.face(
                &[lip, edge, foot, base],
                &[rgb(stone), rgb(0xb7c4c2), rgb(0x546d7b), rgb(0x607988)],
            );
            continue;
        }
        shape.face(&[lip, edge, mid], &[rgb(0x90a395), rgb(stone), rgb(stone)]);
        shape.face(
            &[mid, edge, split],
            &[rgb(stone), rgb(0xc1c5c5), rgb(0xa2b2b9)],
        );
        shape.face(
            &[mid, split, foot, base],
            &[rgb(stone), rgb(0x9cafb8), rgb(0x546a7a), rgb(0x586f83)],
        );
        if index % 3 != 1 {
            let extent = (lip - edge).length() * 0.18;
            let tendril = lip.lerp(mid, 0.48) + (lip - center).normalize() * 0.07;
            shape.face(
                &[lip, lip.lerp(edge, 0.44), tendril],
                &[rgb(0x459440), rgb(0x488c3e), rgb(0x9dc339)],
            );
            if extent > 0.35 && index % 4 == 0 {
                copse(shape, high, extent.min(0.74), 2);
            }
        }
    }
}

fn trail(shape: &mut Shape, route: &[(Vec3, f32)]) {
    let mut previous = None;
    for (index, &(point, width)) in route.iter().enumerate() {
        let from = route[index.saturating_sub(1)].0;
        let to = route[(index + 1).min(route.len() - 1)].0;
        let normal = (to - from).cross(Vec3::Y).normalize();
        let middle = point + Vec3::Y * 0.022;
        let left = middle - normal * width;
        let right = middle + normal * width;
        if let Some((start, end)) = previous {
            shape.face(
                &[start, end, right, left],
                &[rgb(0xeacc86), rgb(0xf3db9d), rgb(0xeac988), rgb(0xffe4ac)],
            );
            shape.tri(
                start,
                left,
                middle.lerp(left, 1.15) + (from - point) * 0.26,
                0xe5cb82,
            );
        }
        previous = Some((left, right));
    }
}

fn column(shape: &mut Shape, base: Vec3, sides: usize, profile: &[(f32, f32, u32)]) {
    let vertex = |index: usize, layer: (f32, f32, u32)| {
        base + ring(TAU * (index as f32 + 0.5) / sides as f32) * layer.1 + Vec3::Y * layer.0
    };
    for index in 0..sides {
        for pair in profile.windows(2) {
            shape.quad(
                vertex(index, pair[0]),
                vertex(index, pair[1]),
                vertex(index + 1, pair[1]),
                vertex(index + 1, pair[0]),
                pair[0].2,
            );
        }
        let top = *profile.last().unwrap();
        shape.tri(
            base + Vec3::Y * top.0,
            vertex(index + 1, top),
            vertex(index, top),
            top.2,
        );
    }
}

fn distant_arch(shape: &mut Shape, anchor: Vec3, angle: f32, scale: f32) {
    let across = ring(-angle) * scale;
    let up = Vec3::Y * scale;
    let point = |span: f32, height: f32| anchor + across * span + up * height;
    let arc = |step: usize, radius: f32| {
        let theta = PI * step as f32 / 8.;
        point(theta.cos() * radius, 1.78 + theta.sin() * radius)
    };
    for index in 0..8 {
        shape.quad(
            arc(index, 1.93),
            arc(index, 2.73),
            arc(index + 1, 2.73),
            arc(index + 1, 1.93),
            0xfff1cd,
        );
        if scale < 2. {
            continue;
        }
        shape.quad(
            arc(index, 2.73),
            arc(index, 2.73) + across.cross(Vec3::Y) * 0.54,
            arc(index + 1, 2.73) + across.cross(Vec3::Y) * 0.54,
            arc(index + 1, 2.73),
            0xd4d0bd,
        );
    }
    let front = across.cross(Vec3::Y) * 0.56;
    shape.quad(
        point(-0.24, 3.91) + front,
        point(0.24, 3.91) + front,
        point(0.37, 4.65) + front,
        point(-0.37, 4.65) + front,
        0xffdb87,
    );
    for sign in [-1., 1.] {
        let pier = point(sign * 2.3, 0.);
        if scale < 2. {
            shape.quad(
                pier - across * 0.52,
                pier + across * 0.52,
                pier + across * 0.42 + up * 1.88,
                pier - across * 0.42 + up * 1.88,
                0xffebc1,
            );
            continue;
        }
        column(
            shape,
            pier,
            4,
            &[
                (0., 0.76 * scale, 0xffebc1),
                (1.95 * scale, 0.63 * scale, 0xfff7d2),
            ],
        );
        shape.quad(
            point(0.36 * sign, 3.98),
            point(0.37 * sign, 3.75),
            point(1.99 * sign, 1.52),
            point(2.1 * sign, 1.79),
            0xe64430,
        );
        shape.quad(
            point(2.86 * sign, 1.72) + front,
            point(1.76 * sign, 1.72) + front,
            point(1.76 * sign, 1.95) + front,
            point(2.86 * sign, 1.95) + front,
            0x367b92,
        );
        let motif = point(2.3 * sign, 0.73) + front;
        shape.quad(
            motif - across * 0.23,
            motif + up * 0.34,
            motif + across * 0.23,
            motif - up * 0.34,
            0x337ba0,
        );
        let ribbon = |step: usize| {
            let phase = step as f32 / 5.;
            point(
                sign * (2.38 + phase * 3.39),
                1.7 - (phase * 6.).sin() * 0.37 - 0.22 * phase,
            )
        };
        for index in 0..5 {
            shape.quad(
                ribbon(index),
                ribbon(index) + up * 0.32,
                ribbon(index + 1) + up * 0.25,
                ribbon(index + 1),
                0xeb4032,
            );
        }
    }
}
fn archway(shape: &mut Shape, base: Vec3, radius: f32, detail: bool) {
    let spring = base + Vec3::Y * radius * 1.28;
    let segments = if detail { 8 } else { 5 };
    let point = |index: usize, width: f32| {
        let angle = PI * index as f32 / segments as f32;
        spring + vec3(angle.cos(), angle.sin(), 0.) * (radius * width)
    };
    let recess = Vec3::Z * 0.074;
    let side = Vec3::X * radius;
    shape.face(
        &[base - side, base + side, spring + side, spring - side],
        &[rgb(0x0e3345), rgb(0x204d53), rgb(0x275361), rgb(0x275361)],
    );
    for index in 0..segments {
        shape.tri(spring, point(index, 1.), point(index + 1, 1.), 0x275361);
        shape.quad(
            point(index, 0.97) + recess,
            point(index, 1.28),
            point(index + 1, 1.28),
            point(index + 1, 0.97) + recess,
            [0xe9d4ae, 0xffefcf, 0xdac7ac][index % 3],
        );
        if detail {
            shape.quad(
                point(index, 0.87),
                point(index, 0.97) + recess,
                point(index + 1, 0.97) + recess,
                point(index + 1, 0.87),
                0x729396,
            );
        }
    }
    for sign in [-1., 1.] {
        let outer = side * sign * 1.27;
        let inner = side * sign * 0.96;
        shape.face(
            &[
                base + outer,
                base + inner,
                spring + inner + recess,
                spring + outer,
            ],
            &[rgb(0xb5ac8e), rgb(0xdab489), rgb(0xffedc6), rgb(0xeee0c8)],
        );
        if detail {
            let offset = side * sign * 1.12;
            column(
                shape,
                base + offset,
                5,
                &[
                    (0., radius * 0.22, 0xd4c9ad),
                    (radius * 1.15, radius * 0.16, 0x267e84),
                    (radius * 1.21, radius * 0.25, 0xffdf9e),
                    (radius * 1.34, radius * 0.26, 0xffefc9),
                ],
            );
            let edge = spring + offset + Vec3::Z * 0.33;
            for index in 0..8 {
                let enter = seed(index + 65) - 0.5;
                let stem = edge + vec3(enter * 1.07, 0.22, seed(index) * 0.21);
                let tip = stem + vec3(0.13 * sign, -0.3 - seed(index + 21) * 0.87, 0.12);
                let back = stem + vec3(0.12, 0.18, -0.48);
                let spread = Vec3::X * 0.136;
                shape.tri(back, stem + spread, stem - spread, 0x9acc3b);
                shape.face(
                    &[stem - spread, tip, stem + spread],
                    &[rgb(0x38893d), rgb(0xa1d332), rgb(0x337f3c)],
                );
            }
        }
    }
}

fn wind_gate(shape: &mut Shape) {
    let base = vec3(5., 4.45, 2.92);
    archway(shape, base, 2.28, true);
    let center = base + vec3(0., 2.92, 0.125);
    for index in 0..12 {
        let ray = |phase: f32| {
            let angle = (index as f32 + phase) * TAU / 12.;
            vec3(angle.sin(), angle.cos(), 0.)
        };
        let length = if index % 3 == 0 { 1.54 } else { 1.03 };
        let field = center - Vec3::Z * 0.067;
        shape.face(
            &[field, field + ray(0.) * 1.87, field + ray(1.) * 1.87],
            &[rgb(0x25b5bb), rgb(0x1c4560), rgb(0x173d56)],
        );
        shape.quad(
            center + ray(0.) * 1.72,
            center + ray(0.) * 1.77,
            center + ray(1.) * 1.77,
            center + ray(1.) * 1.72,
            0x448e96,
        );
        shape.tri(
            center + ray(-0.34) * 0.81,
            center + ray(0.) * length,
            center + ray(0.34) * 0.81,
            0xf6bc54,
        );
        shape.quad(
            center + ray(0.) * 0.68,
            center + ray(1.) * 0.68,
            center + ray(1.) * 0.75,
            center + ray(0.) * 0.75,
            0xfde69f,
        );
    }
    shape.gem(center, vec3(0.37, 0.6, 0.14), 4, 0x5beed5);
    for sign in [-1., 1.] {
        let pier = VENT + Vec3::X * sign * 2.93;
        shadow(shape, pier, vec2(0.77, 0.61), 0x40563a, 0x82b044);
        column(
            shape,
            pier,
            5,
            &[
                (0., 0.49, 0xcabb96),
                (0.37, 0.39, 0xf9e5be),
                (2.35, 0.25, 0x258c96),
                (2.54, 0.35, 0xffdd92),
                (2.67, 0.35, 0xfff0cb),
            ],
        );
        shape.gem(pier + Vec3::Y * 2.97, vec3(0.25, 0.51, 0.25), 5, 0xffad32);
        for level in 0..3 {
            let foot = pier + vec3(0., 0.64 + level as f32 * 0.46, 0.38 - level as f32 * 0.031);
            let crest = foot + vec3(0., 0.39, -0.027);
            for direction in [-1., 1.] {
                let tip = foot + Vec3::X * direction * 0.128;
                shape.quad(
                    crest,
                    tip,
                    tip - Vec3::Y * 0.096,
                    crest - Vec3::Y * 0.142,
                    0x26899b,
                );
            }
        }
    }
}

fn stair(shape: &mut Shape, tile: &Slab) {
    let span = Vec3::X * tile.size.x * 0.5;
    let along = Vec3::Z * tile.size.y * 0.5;
    let front = tile.at + along;
    let back = tile.at - along;
    let drop = Vec3::Y * (tile.at.y - 11.4);
    let corners = [front - span, front + span, back + span, back - span];
    shape.face(
        &corners,
        &[rgb(0xffedc7), rgb(0xffdda1), rgb(0xcfb992), rgb(0xe6cc9f)],
    );
    for index in 0..4 {
        let left = corners[index];
        let right = corners[(index + 1) % 4];
        shape.face(
            &[left, left - drop, right - drop, right],
            &[rgb(0xd5ccd6), rgb(0x778992), rgb(0x889899), rgb(0xdad2dc)],
        );
    }
}

fn summit(shape: &mut Shape, detail: bool) {
    let ridges = [
        (vec3(-1.8, 15.8, -7.), vec3(3.7, 12.6, 5.9)),
        (vec3(-4.2, 12.8, -3.1), vec3(3.5, 9.7, 3.7)),
        (vec3(-7.8, 9.8, -5.4), vec3(3.8, 7.2, 4.6)),
        (vec3(-1.4, 11.4, 0.6), vec3(2.45, 8.2, 2.27)),
        (vec3(0.9, 9.3, 2.1), vec3(2.06, 5.8, 1.27)),
        (vec3(7.8, 12.8, -13.5), vec3(6.7, 10.3, 3.5)),
        (vec3(12., 15.25, -4.7), vec3(3.6, 12.2, 4.1)),
        (vec3(15.7, 11.6, -7.8), vec3(3.86, 9., 5.85)),
        (vec3(18.8, 8.1, -6.5), vec3(3.43, 6.1, 4.1)),
        (vec3(12.83, 13.85, -0.4), vec3(2.93, 10.3, 3.17)),
        (vec3(9.22, 9.7, 1.27), vec3(2.42, 6.65, 2.13)),
    ];
    for (index, (top, size)) in ridges.into_iter().enumerate() {
        let sides = if detail {
            6
        } else if matches!(index, 1 | 3 | 4 | 9 | 10) {
            5
        } else {
            4
        };
        outcrop(shape, top, size, sides, true);
        if detail || !matches!(index, 0 | 2 | 5 | 6 | 8) {
            copse(
                shape,
                top - Vec3::Y * 0.1,
                size.x.min(3.7) * 0.47,
                if detail && matches!(index, 0 | 2 | 4 | 8 | 9) {
                    2
                } else {
                    1
                },
            );
        }
    }
    trail(
        shape,
        &[
            (vec3(3.7, 18., -1.21), 1.18),
            (vec3(4.8, 18., -3.), 1.54),
            (vec3(4.4, 18., -5.8), 1.24),
            (vec3(5., 18., -8.8), 2.28),
            (vec3(5.2, 18., -11.7), 1.5),
        ],
    );
    trail(
        shape,
        &[
            (vec3(6.3, 18., -7.7), 0.9),
            (vec3(8.8, 18., -7.24), 1.08),
            (vec3(10.95, 18., -7.87), 0.93),
        ],
    );
    trail(
        shape,
        &[
            (vec3(5., 14.5, 1.98), 1.61),
            (vec3(5., 14.5, 0.49), 1.35),
            (vec3(7.6, 14.5, 0.48), 1.08),
            (vec3(10.3, 14.5, 0.87), 0.84),
        ],
    );
    for index in 0..3 {
        archway(
            shape,
            vec3(2.35 + index as f32 * 2.62, 14.46, -0.19),
            1.02,
            false,
        );
    }
    let arch = SPIRE - Vec3::Z * 1.6;
    for (index, (center, radius)) in [
        (vec3(0.45, 17.99, -1.65), 1.25),
        (vec3(7.85, 17.82, -1.14), 1.12),
        (vec3(10.43, 17.95, -10.82), 1.41),
        (vec3(2.05, 14.28, 2.31), 1.3),
        (vec3(7.89, 14.25, 2.17), 1.49),
    ]
    .into_iter()
    .enumerate()
    {
        copse(
            shape,
            center,
            radius,
            if detail && index % 2 == 1 { 2 } else { 1 },
        );
    }
    for (center, size) in [
        (vec3(1.18, 13.95, 1.72), vec3(2.56, 10.34, 1.44)),
        (vec3(8.84, 12.07, 1.94), vec3(2.32, 8.72, 1.49)),
    ] {
        outcrop(shape, center, size, if detail { 7 } else { 5 }, true);
    }
    if detail {
        shape.append(&props::arch(), pose(arch, 0., 2.13));
        wind_gate(shape);
        for sign in [-1., 1.] {
            shadow(
                shape,
                arch + Vec3::X * 4.9 * sign,
                vec2(1.5, 2.),
                0x415944,
                0x8fb344,
            );
        }
    } else {
        distant_arch(shape, arch, 0., 2.13);
        archway(shape, vec3(5., 4.45, 2.92), 2.28, false);
        shape.gem(vec3(5., 7.37, 3.05), vec3(0.37, 0.6, 0.14), 4, 0x5beed5);
    }
}
fn planks(shape: &mut Shape, slab: &Slab, detail: bool) {
    let center = slab.at;
    let (axis, cross, length, width) = if slab.size.x > slab.size.y {
        (Vec3::X, Vec3::Z, slab.size.x, slab.size.y)
    } else {
        (Vec3::Z, Vec3::X, slab.size.y, slab.size.x)
    };
    let span = cross * width * 0.5;
    let moving = slab.kind == Tile::Board;
    let bridge = moving || slab.kind == Tile::Plank;
    shape.block(
        center - Vec3::Y * 0.167,
        vec3(slab.size.x, 0.304, slab.size.y),
        if detail { 0x773f30 } else { 0xcc8750 },
    );
    if detail {
        let pitch = match slab.kind {
            Tile::Rope => 0.92,
            Tile::Dock => 0.54,
            _ => 0.61,
        };
        let count = (length / pitch).round() as usize;
        let pitch = length / count as f32;
        for index in 0..count {
            let start = center + axis * (index as f32 * pitch - length * 0.5);
            let height = Vec3::Y * (0.005 + seed(index + 39) * 0.011);
            let front = start + height + axis * 0.024;
            let back = start + height + axis * pitch;
            let offset = span + cross * (seed(index + 20) * 0.036);
            let light =
                [0xf0b573, 0xecaa69, 0xde9859, 0xf4b676, 0xe5a05b][(seed(index + 8) * 5.) as usize];
            shape.face(
                &[front - offset, back - offset, back + offset, front + offset],
                &[rgb(0xca8152), rgb(light), rgb(light), rgb(0xdf965f)],
            );
            shape.face(
                &[
                    front - offset,
                    front + offset,
                    start + span - Vec3::Y * 0.019,
                    start - span - Vec3::Y * 0.019,
                ],
                &[rgb(0xf6c37a), rgb(0xf2bb77), rgb(0x9c5131), rgb(0x864731)],
            );
            if matches!(slab.kind, Tile::Climb | Tile::Rope)
                || (slab.kind == Tile::Dock && index < count / 2)
            {
                continue;
            }
            for sign in [-1., 1.] {
                let edge = offset * sign;
                let nail =
                    front.lerp(back, 0.39 + seed(index) * 0.19) + edge * 0.88 + Vec3::Y * 0.008;
                shape.tri(
                    nail - axis * 0.039,
                    nail + cross * 0.038,
                    nail + axis * 0.033,
                    0x603834,
                );
                let grain = nail - edge * (0.14 + seed(index + 46) * 0.56)
                    + axis * (seed(index + 3) - 0.5) * 0.24;
                shape.tri(
                    grain - axis * 0.012,
                    grain + axis * 0.014,
                    grain - edge * (seed(index + 65) * 0.62 + 0.11),
                    if sign > 0. { 0xfec983 } else { 0xb46e42 },
                );
            }
        }
    }
    if bridge {
        for sign in [-1., 1.] {
            let line = center + cross * 0.91 * sign + Vec3::Y * 0.032;
            let left = line - axis * (length * 0.5);
            let right = line + axis * (length * 0.5);
            let stroke = cross * 0.103;
            shape.quad(
                left - stroke,
                left + stroke,
                right + stroke,
                right - stroke,
                0xfffdd9,
            );
            if detail {
                for index in 0..6 {
                    let edge = left.lerp(right, seed(index + 9) * 0.91) + stroke * sign;
                    shape.tri(
                        edge,
                        edge + stroke * 0.42 * sign,
                        edge + axis * 0.32,
                        0xffefc6,
                    );
                }
            }
        }
    }
    if moving {
        for sign in [-1., 1.] {
            let end = center + axis * sign * (length * 0.5 - 0.124);
            shape.block(end, vec3(0.23, 0.052, width + 0.06), 0x476070);
            shape.block(
                end - Vec3::Y * 0.132,
                vec3(0.213, 0.3, width + 0.043),
                0x2c485d,
            );
            for offset in [-1.13, -0.62, 0.62, 1.13] {
                shape.gem(
                    end + cross * offset + Vec3::Y * 0.03,
                    vec3(0.066, 0.042, 0.066),
                    4,
                    0xeab570,
                );
            }
        }
    }
}

fn handrail(shape: &mut Shape, from: Vec3, to: Vec3, sag: f32) {
    let knot = |index: usize| {
        let step = index as f32 / 4.;
        from.lerp(to, step) - Vec3::Y * (4. * sag * step * (1. - step))
    };
    let width = Vec3::Y * 0.056;
    for step in 0..4 {
        let left = knot(step);
        let right = knot(step + 1);
        shape.face(
            &[left, right, right + width, left + width],
            &[rgb(0xb9723e), rgb(0xd3924e), rgb(0xffeaae), rgb(0xffdf8d)],
        );
    }
}

fn deck(shape: &mut Shape, slab: &Slab, detail: bool) {
    planks(shape, slab, detail);
    if slab.kind == Tile::Board || (!detail && slab.kind == Tile::Plank) {
        return;
    }
    let dock = slab.kind == Tile::Dock;
    let (axis, cross, length, width) = if dock {
        (Vec3::Z, Vec3::X, slab.size.y, slab.size.x)
    } else {
        (Vec3::X, Vec3::Z, slab.size.x, slab.size.y)
    };
    let count = if detail {
        (length / 4.).ceil() as usize
    } else {
        2
    };
    let pitch = (length - 0.43) / count as f32;
    for sign in [-1., 1.] {
        for index in 0..=count {
            let anchor = slab.at
                + axis * (index as f32 - count as f32 * 0.5) * pitch
                + cross * sign * (width * 0.5 - 0.107);
            let high = 0.62 + seed(index + 67) * 0.12;
            if detail {
                column(
                    shape,
                    anchor,
                    4,
                    &[(-3.4, 0.196, 0x8b4a32), (high, 0.169, 0xe6a561)],
                );
                let wrap = anchor + Vec3::Y * 0.39;
                let height = Vec3::Y * 0.093;
                for normal in [axis, -axis, -cross * sign, cross * sign] {
                    let edge = normal * 0.133;
                    let side = edge.cross(Vec3::Y);
                    shape.quad(
                        wrap + edge - side,
                        wrap + edge + side,
                        wrap + edge + side + height,
                        wrap + edge - side + height,
                        0xffc577,
                    );
                }
                if dock {
                    let center = anchor - cross * sign * 0.18;
                    shadow(shape, center, vec2(0.276, 0.235), 0x723732, 0xc97e49);
                    let end = anchor + Vec3::Y * (high + 0.005);
                    shape.quad(
                        end - axis * 0.09,
                        end - cross * 0.09,
                        end + axis * 0.09,
                        end + cross * 0.09,
                        0xb86936,
                    );
                }
                if index < count {
                    let start = anchor + Vec3::Y * 0.41;
                    handrail(
                        shape,
                        start,
                        start + axis * pitch,
                        if dock { 0.19 } else { 0.13 },
                    );
                }
            } else {
                column(
                    shape,
                    anchor,
                    4,
                    &[(-3.4, 0.19, 0x8a5134), (high, 0.146, 0xffd588)],
                );
            }
        }
    }
}

fn climbing_rope(shape: &mut Shape, top: Vec3, bottom: f32) {
    let drop = top.y - bottom;
    for sign in [-1., 1.] {
        let start = top + Vec3::X * sign * 0.586;
        shape.beam(start, start - Vec3::Y * drop, 0.086, 0x965737);
    }
    let steps = (drop / 0.56).round() as usize;
    for index in 0..steps {
        let rung = top - Vec3::Y * (index as f32 + 0.45) * drop / steps as f32;
        let width = Vec3::X * 0.71;
        let depth = Vec3::Y * 0.106;
        shape.face(
            &[
                rung - width,
                rung + width,
                rung + width - depth,
                rung - width - depth,
            ],
            &[rgb(0xffdb86), rgb(0xffbe65), rgb(0xaf5931), rgb(0xc66e34)],
        );
        shape.quad(
            rung - width,
            rung + width,
            rung + width - Vec3::Z * 0.115,
            rung - width - Vec3::Z * 0.115,
            0xffda8b,
        );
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
    let mut shape = Shape::default();
    for (origin, width, drift) in [
        (vec3(-23.1, 19.8, -71.4), 5.1, 0.46),
        (vec3(-13.45, 22.8, -76.1), 4.8, -0.23),
        (vec3(-5.9, 20.2, -70.1), 5., 0.67),
        (vec3(-1.1, 13.2, -62.5), 2.4, -0.56),
        (vec3(-26.3, 12.7, -63.2), 2.9, 0.64),
    ] {
        let profile = |index: usize| {
            let across = index as f32 / 3. - 0.5;
            let edge = origin + vec3(width * across, 0., 0.24 * seed(index + 4));
            let base = edge + vec3(drift + across * 0.88, 0.9 - origin.y, 2.72);
            [
                edge - vec3(across * 0.85, 0.84, 2.88),
                edge,
                edge + vec3(drift * 0.27, -0.66, 0.95),
                edge + vec3(drift * 0.55, -3.16, 1.69),
                base,
            ]
        };
        for index in 0..3 {
            let left = profile(index);
            let right = profile(index + 1);
            for level in 0..4 {
                shape.quad(
                    left[level],
                    right[level],
                    right[level + 1],
                    left[level + 1],
                    0xe3ffff,
                );
            }
            let plume = left[4].lerp(right[4], 0.5) + Vec3::Y * 0.82;
            shape.gem(
                plume,
                vec3(width * 0.37, 0.95 + seed(index + 25), 1.74),
                3,
                0xcbffff,
            );
        }
    }
    shape
}

fn ravine(shape: &mut Shape, detail: bool) {
    let cliffs = [
        (vec3(-21.4, 21.9, -79.9), vec3(8.3, 23., 5.67)),
        (vec3(-11.6, 22.76, -81.), vec3(8.9, 24., 5.8)),
        (vec3(-3.9, 20., -74.7), vec3(7.4, 21., 4.65)),
        (vec3(-25.16, 19.53, -75.9), vec3(5.6, 21., 4.62)),
        (vec3(-18.25, 24.96, -76.), vec3(3.78, 26., 4.2)),
        (vec3(-9.56, 17.63, -74.33), vec3(2.52, 18., 4.58)),
        (vec3(-28.51, 16.72, -70.81), vec3(3.55, 18., 5.86)),
        (vec3(-1.08, 13.17, -67.), vec3(4.68, 14., 4.23)),
        (vec3(-26.45, 12.61, -67.3), vec3(3.74, 14., 4.16)),
        (vec3(-20.6, 10.91, -68.56), vec3(1.85, 12., 2.55)),
        (vec3(-8.7, 10.8, -66.83), vec3(1.49, 12., 2.35)),
        (vec3(-3.1, 8.3, -62.09), vec3(2.04, 9., 3.1)),
        (vec3(-24.1, 10.53, -60.7), vec3(2.57, 11., 3.46)),
        (vec3(-18.24, 6.7, -65.97), vec3(1.96, 7.7, 1.4)),
        (vec3(-20.7, 7.75, -45.2), vec3(3.82, 9., 4.92)),
        (vec3(-4.06, 6.92, -46.1), vec3(3.68, 8., 3.74)),
    ];
    for (index, (top, size)) in cliffs.into_iter().enumerate() {
        outcrop(shape, top, size, if detail { 7 } else { 4 }, true);
        if (detail && index % 2 == 0) || index % 5 == 0 {
            copse(
                shape,
                top,
                size.x.min(3.2) * 0.56,
                if detail { 2 } else { 1 },
            );
        }
    }
    if detail {
        shape.append(&props::tree(), pose(vec3(-23.76, 10.2, -60.79), 0.33, 0.78));
        for (top, size) in [
            (vec3(-23.1, 19.74, -74.64), vec3(4.42, 20.27, 3.45)),
            (vec3(-6., 20.15, -73.02), vec3(3.88, 20.71, 3.71)),
            (vec3(-14., 22.78, -79.23), vec3(4.3, 23.01, 3.69)),
        ] {
            outcrop(shape, top, size, 6, true);
        }
        for (top, size) in [
            (vec3(-6.21, 5.12, -60.41), vec3(2.1, 6., 2.7)),
            (vec3(-15.71, 6.4, -65.56), vec3(1.66, 7., 1.57)),
            (vec3(-10.38, 5.2, -67.69), vec3(1.2, 6., 1.64)),
            (vec3(-21.15, 3.53, -57.21), vec3(1.45, 4., 1.7)),
        ] {
            outcrop(shape, top, size, 5, true);
        }
    }
    trail(
        shape,
        &[
            (vec3(-14., 9.2, -65.5), 1.04),
            (BELLS[1], 2.34),
            (vec3(-14., 9.2, -71.41), 1.28),
        ],
    );
    trail(
        shape,
        &[
            (vec3(-14., 10.2, -41.), 1.13),
            (vec3(-14.6, 10.2, -44.5), 1.29),
            (vec3(-14., 10.2, -48.), 0.95),
        ],
    );
}

fn causeway(shape: &mut Shape, slab: &Slab, detail: bool) {
    let center = slab.at;
    let span = Vec3::Z * slab.size.y * 0.5;
    let count = if detail { 11 } else { 3 };
    let pitch = slab.size.x / count as f32;
    shape.block(
        center - Vec3::Y * 1.5,
        vec3(slab.size.x, 2.92, slab.size.y - 0.08),
        0x807e86,
    );
    for index in 0..count {
        let point = |step: usize, sign: f32| {
            let offset = (seed(step + 13) - 0.5) * 0.21;
            center
                + Vec3::X * (step as f32 * pitch - slab.size.x * 0.5 + offset * sign)
                + span * sign
        };
        let start = |sign| point(index, sign) + Vec3::X * 0.014;
        let end = |sign| point(index + 1, sign) - Vec3::X * 0.014;
        let tone = [0xffe8bf, 0xffefcf, 0xffe0b7, 0xf7dcb7][index % 4];
        shape.face(
            &[start(-1.), start(1.), end(1.), end(-1.)],
            &[rgb(0xe4c49d), rgb(tone), rgb(0xf2d3ad), rgb(tone)],
        );
        for sign in [-1., 1.] {
            let left = start(sign);
            let right = end(sign);
            shape.face(
                &[left, right, right - Vec3::Y * 1.8, left - Vec3::Y * 1.8],
                &[rgb(0xd1c9d3), rgb(0xabb4bf), rgb(0x5e768c), rgb(0x668799)],
            );
            if detail {
                let inset = span * sign * 0.153;
                let height = Vec3::Y * (0.092 + seed(index + 47) * 0.072);
                let lip = left + Vec3::X * 0.032 + height;
                let rim = right - Vec3::X * 0.061 + height;
                shape.quad(lip, rim, rim - inset, lip - inset, 0xffecc7);
                shape.quad(
                    lip - inset,
                    rim - inset,
                    right - inset,
                    left - inset,
                    0xccac87,
                );
                shape.quad(lip, rim, right, left, 0xdbbd9e);
                shape.tri(lip, lip - inset, left - inset, 0xc2a389);
                shape.tri(rim, rim - inset, right - inset, 0xc2a389);
                shape.tri(
                    left - inset * 0.86 + Vec3::Y * 0.01,
                    left.lerp(right, 0.24) - inset * 0.83 + Vec3::Y * 0.01,
                    left.lerp(right, 0.14) - inset * (1.35 + seed(index)) + Vec3::Y * 0.01,
                    0xadc344,
                );
            }
        }
    }
    for index in 0..5 {
        for sign in [-1., 1.] {
            let base = center + Vec3::X * (index as f32 * 3.84 - 7.04) + span * sign * 0.938;
            let height = if index == 0 || index == 4 { 0.69 } else { 0.48 };
            if !detail {
                let shoulder = base + Vec3::Y * (height + 0.18);
                shape.quad(
                    base - Vec3::X * 0.31,
                    base + Vec3::X * 0.31,
                    shoulder + Vec3::X * 0.23,
                    shoulder - Vec3::X * 0.23,
                    0xffeaca,
                );
                continue;
            }
            column(
                shape,
                base,
                4,
                &[
                    (0., 0.415, 0xffedc8),
                    (height, 0.27, 0xc9ac88),
                    (height + 0.05, 0.383, 0xffdaa1),
                    (height + 0.18, 0.309, 0xffefcc),
                ],
            );
            if detail {
                let crest = base + vec3(-0.253, 0.264, 0.);
                let up = vec3(0.031, 0.173, 0.);
                let across = Vec3::Z * 0.146;
                shape.quad(crest - across, crest + up, crest + across, crest, 0x237da1);
                shape.tri(
                    crest + up * 0.59,
                    crest - across * 0.3,
                    crest + across * 0.3,
                    0x54c5bf,
                );
            }
        }
    }
}

fn grotto(shape: &mut Shape, slab: &Slab, detail: bool) {
    let top = slab.at;
    let rim = vec3(2.5, 0., 2.);
    shape.block(
        top - Vec3::Y * 0.84,
        vec3(slab.size.x, 1.68, slab.size.y),
        0xa4a6ab,
    );
    shape.face(
        &[
            top - rim,
            top + vec3(-2.5, 0., 2.),
            top + rim,
            top + vec3(2.5, 0., -2.),
        ]
        .map(|point| point + Vec3::Y * 0.012),
        &[rgb(0xfce2b3), rgb(0xdbcca9), rgb(0x6b8b8a), rgb(0x779598)],
    );
    let roof = vec3(64.55, 4.83, 13.46);
    for (point, size) in [
        (vec3(65.91, 4.53, 13.39), vec3(1.25, 4.7, 2.71)),
        (vec3(63.35, 4.09, 14.97), vec3(1.58, 4.3, 0.98)),
        (vec3(64.7, 3.8, 11.23), vec3(1.2, 4.1, 0.71)),
    ] {
        outcrop(shape, point, size, if detail { 5 } else { 4 }, true);
    }
    outcrop(
        shape,
        roof,
        vec3(2.48, 0.91, 2.24),
        if detail { 8 } else { 5 },
        true,
    );
}

fn breakwater(shape: &mut Shape, detail: bool) {
    for (index, (top, size)) in [
        (vec3(48.8, 2.63, 4.2), vec3(1.74, 2.96, 1.33)),
        (vec3(51.18, 3.54, 3.15), vec3(1.11, 3.76, 1.54)),
        (vec3(52.75, 4.52, 2.86), vec3(1.68, 4.84, 1.67)),
        (vec3(54.62, 2.74, 3.62), vec3(1.59, 3.25, 1.33)),
        (vec3(60.58, 2.82, 4.), vec3(1.21, 3.08, 1.65)),
        (vec3(63.28, 3.86, 3.67), vec3(2.1, 4.2, 1.88)),
        (vec3(62.96, 2.42, 15.85), vec3(1.15, 2.86, 1.27)),
    ]
    .into_iter()
    .enumerate()
    {
        outcrop(
            shape,
            top,
            size,
            if detail { 5 } else { 4 },
            index == 2 || index == 5,
        );
    }
    if detail {
        for index in 0..3 {
            let edge = vec3(49. + index as f32 * 4.8, 1.925, 13.17);
            outcrop(shape, edge, vec3(0.66, 1.2, 0.48), 4, true);
        }
    }
}
fn cottage() -> Shape {
    let mut shape = Shape::default();
    let ridge = vec3(0., 4.39, -0.21);
    for sign in [-1., 1.] {
        let end = Vec3::X * sign * 2.;
        let side = Vec3::Z * sign * 1.86;
        let wall = Vec3::Y * 2.9;
        shape.quad(
            side - end,
            side + end,
            side + end + wall,
            side - end + wall,
            0xffebc6,
        );
        shape.quad(
            end - side,
            end + side,
            end + side + wall,
            end - side + wall,
            0xffdeac,
        );
        shape.tri(end - side + wall, end + side + wall, end + ridge, 0xffeaca);
        let eave = side * 1.21 + Vec3::Y * 2.77;
        let span = end * 1.14;
        shape.face(
            &[eave - span, eave + span, ridge + span, ridge - span],
            &[rgb(0xc34b27), rgb(0xe5572a), rgb(0xfc8840), rgb(0xff9753)],
        );
        for offset in [-0.55, 0.55] {
            let pane = side * 1.025 + end * offset + Vec3::Y * 1.48;
            let width = end * 0.23;
            let height = Vec3::Y * 0.62;
            shape.quad(
                pane - width - height,
                pane + width - height,
                pane + width + height,
                pane - width + height,
                0x1d645e,
            );
        }
    }
    column(
        &mut shape,
        vec3(1.34, 3.44, -0.45),
        4,
        &[(0., 0.36, 0xffe9ac), (1.74, 0.39, 0xb64729)],
    );
    shape
}

fn skiff() -> Shape {
    let mut shape = Shape::default();
    for sign in [-1., 1.] {
        let side = vec3(0., 0.91, sign * 0.84);
        let bow = vec3(-2.56, 1.21, 0.);
        let stern = vec3(2.34, 1.1, sign * 0.46);
        shape.quad(
            bow,
            side,
            side * 0.53 - Vec3::Y * 0.8,
            bow - Vec3::Y,
            0x9c4c32,
        );
        shape.quad(
            side,
            stern,
            stern - Vec3::Y,
            side * 0.53 - Vec3::Y * 0.8,
            0x71382d,
        );
        shape.tri(bow, side, stern, 0xc97738);
    }
    let mast = vec3(-0.42, 0., 0.);
    shape.tri(
        mast + Vec3::Y * 0.89,
        mast + Vec3::Y * 5.9,
        vec3(-0.53, 0.89, 0.),
        0x633638,
    );
    shape.tri(
        vec3(-2.41, 1.42, 0.),
        vec3(-0.59, 1.56, 0.),
        vec3(-0.57, 5.3, 0.),
        0xffe6b0,
    );
    shape.quad(
        mast + Vec3::Y * 1.63,
        vec3(2.09, 1.76, 0.),
        vec3(0.43, 5.55, 0.),
        mast + Vec3::Y * 5.34,
        0xfff9df,
    );
    shape.tri(
        mast + Vec3::Y * 6.09,
        mast + Vec3::Y * 5.61,
        vec3(0.94, 5.72, 0.),
        0xff542f,
    );
    shape
}

fn lookout(shape: &mut Shape, detail: bool) {
    let base = HOUSES[2] + vec3(0.49, 3.4, -0.74);
    column(
        shape,
        base,
        8,
        &[
            (0., 1.14, 0xffe8bb),
            (2.2, 1.03, 0xad502e),
            (2.42, 1.23, 0xffe6b5),
            (3.87, 1.03, 0x89412f),
            (4., 1.42, 0xe35c31),
            (5.17, 0.12, 0xffb746),
        ],
    );
    if detail {
        for index in 0..8 {
            let normal = ring(index as f32 * TAU / 8.);
            let width = normal.cross(Vec3::Y) * 0.289;
            let window = base + normal * 1.144 + Vec3::Y * 2.61;
            let high = window - normal * 0.087 + Vec3::Y * 0.75;
            shape.quad(
                window - width,
                window + width,
                high + width,
                high - width,
                0x25455c,
            );
            shape.tri(high - width, high + width, high + Vec3::Y * 0.24, 0x20445d);
        }
    }
    let mast = base + Vec3::Y * 6.21;
    shape.beam(mast - Vec3::Y * 1.18, mast, 0.075, 0x8f4e30);
    shape.tri(
        mast,
        mast - Vec3::Y * 0.57,
        mast + vec3(1.78, -0.33, 0.47),
        0xff5131,
    );
}

fn harbor(shape: &mut Shape, detail: bool) {
    let house = detail.then(props::house);
    let distant = cottage();
    for (index, at) in HOUSES.into_iter().enumerate() {
        let turn = [0.81, -0.34, 0.26, -0.96, 0.18, -0.53][index];
        let height = [0.96, 0.89, 1.03, 1.22, 0.88, 1.11][index];
        let transform = pose(at, turn, 1.) * Mat4::from_scale(vec3(1., height, 1.));
        let model = if matches!(index, 2 | 3) {
            &distant
        } else {
            house.as_ref().unwrap_or(&distant)
        };
        shape.append(model, transform);
        shadow(
            shape,
            at + vec3(0.41, 0., -0.31),
            vec2(3.3, 2.64),
            0x264636,
            0x7fb540,
        );
    }
    lookout(shape, detail);
    let mut boat = if detail { props::boat() } else { skiff() };
    for vertex in &mut boat.verts {
        vertex.rgba[3] = 200
    }
    for (point, turn, scale) in [
        (vec3(-5.59, 1.83, 46.6), -0.18, 1.),
        (vec3(5.73, 1.83, 46.9), 0.68, 0.91),
    ] {
        shape.append(&boat, pose(point, turn, scale));
    }
    shape.append(&skiff(), pose(vec3(13.72, 1.83, 44.7), 1.94, 0.82));
    for (index, (top, size)) in [
        (vec3(-10.78, 3.39, 42.84), vec3(2.95, 3.92, 1.89)),
        (vec3(-8.48, 2.68, 44.18), vec3(1.25, 2.9, 1.18)),
        (vec3(-4.65, 2.88, 44.6), vec3(1.71, 3.16, 0.91)),
        (vec3(3.65, 2.73, 44.46), vec3(1.43, 2.95, 0.95)),
        (vec3(9.76, 3.31, 43.12), vec3(2.43, 3.84, 1.29)),
        (vec3(11.82, 2.56, 43.36), vec3(1.53, 3.15, 1.35)),
        (vec3(14.9, 3.81, 41.33), vec3(2.93, 4.28, 1.54)),
    ]
    .into_iter()
    .enumerate()
    {
        if detail || matches!(index, 0 | 4 | 6) {
            let turf = matches!(index, 0 | 4 | 6);
            outcrop(shape, top, size, if turf && detail { 5 } else { 4 }, turf);
        }
    }
}

fn mill(shape: &mut Shape, detail: bool) {
    if detail {
        shape.append(&props::mill(), pose(MILL, FRAC_PI_2, 1.));
        shadow(
            shape,
            MILL + vec3(0.39, 0., 0.21),
            vec2(3.75, 3.31),
            0x264938,
            0x94ba41,
        );
        for offset in [-2.48, 1.68, 2.54] {
            let brace = vec3(-59. + offset, 11.77, -1.27);
            shape.beam(brace, brace - vec3(0., 1.43, 1.52), 0.18, 0x844529);
        }
    } else {
        column(
            shape,
            MILL,
            7,
            &[
                (0., 3., 0xffefd0),
                (8.03, 2.32, 0x903629),
                (8.22, 2.71, 0xe45a2a),
                (10.83, 0.046, 0xffba3c),
            ],
        );
    }
    for (index, (top, size)) in [
        (vec3(-55.42, 3.21, 4.69), vec3(1.83, 3.71, 1.87)),
        (vec3(-53.36, 2.67, 3.42), vec3(1.01, 3., 1.27)),
        (vec3(-54.05, 3.64, -5.34), vec3(1.96, 4.26, 2.5)),
        (vec3(-57., 4.09, -8.98), vec3(2.86, 4.5, 1.71)),
        (vec3(-62.79, 4.44, 6.9), vec3(3.32, 4.62, 1.58)),
        (vec3(-48.57, 2.84, 5.41), vec3(1.35, 3.21, 1.57)),
        (vec3(-46.4, 3.07, -4.04), vec3(1.61, 3.45, 1.49)),
    ]
    .into_iter()
    .enumerate()
    {
        outcrop(
            shape,
            top,
            size,
            if detail { 5 } else { 4 },
            !matches!(index, 1 | 5),
        );
    }
    trail(
        shape,
        &[
            (vec3(-56.1, 3., 0.), 1.14),
            (vec3(-59.9, 3., 0.2), 1.35),
            (BELLS[0], 1.78),
            (vec3(-65.51, 3., -0.46), 1.11),
        ],
    );
}
pub fn district(game: &Game, zone: usize, detail: bool) -> Shape {
    let mut geo = Shape::default();
    for tile in &game.tiles {
        if region(tile.at) != zone {
            continue;
        }
        match tile.kind {
            Tile::Dock | Tile::Plank => deck(&mut geo, tile, detail),
            Tile::Grass if zone == 2 => {
                let platform = Slab {
                    at: tile.at - Vec3::Z * 0.5,
                    size: tile.size + Vec2::Y,
                    ..*tile
                };
                cliff(&mut geo, &platform, detail);
            }
            Tile::Grass | Tile::Tower => cliff(&mut geo, tile, detail),
            Tile::Climb => {
                if zone == 1 {
                    planks(&mut geo, tile, detail);
                } else {
                    cliff(&mut geo, tile, detail);
                }
                if detail {
                    let top = tile.at + Vec3::Z * (tile.size.y * 0.5 + 0.114);
                    climbing_rope(&mut geo, top, if tile.at.z < -60. { 9.2 } else { 3. });
                }
            }
            Tile::Stone if zone == 3 && tile.size.x > 10. => causeway(&mut geo, tile, detail),
            Tile::Stone if zone == 3 => grotto(&mut geo, tile, detail),
            Tile::Stone if zone == 4 && tile.size.x > 3. => {
                let shelf = Slab {
                    at: tile.at - Vec3::Z * 6.,
                    size: tile.size + Vec2::Y * 12.,
                    ..*tile
                };
                cliff(&mut geo, &shelf, detail);
            }
            Tile::Stone if zone == 4 => stair(&mut geo, tile),
            _ => (),
        }
    }
    match zone {
        0 => harbor(&mut geo, detail),
        1 => mill(&mut geo, detail),
        2 => ravine(&mut geo, detail),
        3 => breakwater(&mut geo, detail),
        4 => summit(&mut geo, detail),
        _ => unreachable!(),
    }
    if (1..=3).contains(&zone) {
        let anchor = BELLS[zone - 1];
        let angle = [0., FRAC_PI_2, 0., -FRAC_PI_2][zone];
        if detail {
            geo.append(&props::arch(), pose(anchor, angle, 1.));
        } else {
            distant_arch(&mut geo, anchor, angle, 1.);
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
pub fn meadow(sparse: bool) -> Shape {
    let mut geo = Shape::default();
    for index in 0..if sparse { 10 } else { 26 } {
        let root = vec3(
            seed(index + 60) * 3.2 - 1.6,
            -0.08,
            seed(index + 502) * 3.2 - 1.6,
        );
        let width = ring(seed(index) * TAU) * if sparse { 0.046 } else { 0.039 };
        let height = Vec3::Y * (0.19 + seed(index + 35) * 0.23);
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
                vec3(0.047, 0.029, 0.047),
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
            planks(&mut geo, tile, true);
        }
    }
    climbing_rope(&mut geo, vec3(-11.15, 9.4, -65.24), 3.);
    geo
}

#[test]
fn district_mesh_budgets() {
    let game = Game::new(Default::default(), true);
    for (zone, limit) in [3400, 2250, 2250, 1550, 2200].into_iter().enumerate() {
        let near = district(&game, zone, true).indices.len() / 3;
        let far = district(&game, zone, false).indices.len() / 3;
        println!("district {zone} near {near}/{limit} far {far}/819");
        assert!(
            near <= limit,
            "district {zone} uses {near} triangles up close"
        );
        assert!(
            far < 820,
            "district {zone} uses {far} triangles at a distance"
        );
    }
}
