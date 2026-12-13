use glam::{vec2, vec3, Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::TAU;
pub const KID: Vec3 = vec3(1.65, 3., 54.);
pub const KITE: Vec3 = vec3(0., 3., 51.5);
pub const MILL: Vec3 = vec3(-60., 3., -5.);
pub const SPIRE: Vec3 = vec3(5., 18., -7.);
pub const VENT: Vec3 = vec3(5., 4.5, 5.);
pub const BELLS: [Vec3; 3] = [vec3(-63., 3., 0.), vec3(-14., 9.2, -68.), vec3(65., 3., 8.)];
pub const WHEELS: [Vec3; 8] = [
    vec3(-1.45, 3., 55.),
    vec3(-43.6, 3., -1.45),
    vec3(-56., 3., 1.65),
    vec3(-14., 3., -38.5),
    vec3(44., 3., 9.25),
    vec3(3.5, 4.5, 7.),
    vec3(7., 14.5, 0.5),
    vec3(8., 18., -4.5),
];
pub const SAILS: [Vec3; 2] = [vec3(-59., 3., 0.), vec3(5., 18., -9.)];
pub const SHARDS: [Vec3; 3] = [
    vec3(-60., 12., -2.),
    vec3(-19., 13.2, -69.),
    vec3(64., 1.85, 13.),
];
pub const SMALL: Vec3 = vec3(-58., 12., -2.);
pub const SAFE: [Vec3; 9] = [
    vec3(0., 3., 55.),
    vec3(0., 3., 38.),
    vec3(-42., 3., 0.),
    vec3(-55.6, 3., 0.),
    vec3(-14., 3., -37.),
    vec3(42., 3., 8.),
    vec3(5., 4.5, 8.),
    vec3(5., 14.5, 1.),
    vec3(5., 18., -3.),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Dock,
    Plank,
    Stone,
    Grass,
    Climb,
    Reef,
    Tower,
    Board,
    Shortcut,
    Rope,
}
#[derive(Clone, Copy)]
pub struct Slab {
    pub at: Vec3,
    pub size: Vec2,
    pub kind: Tile,
}
impl Slab {
    pub fn covers(&self, point: Vec2, margin: f32) -> bool {
        ((point - self.at.xz()).abs() - self.size * 0.5).max_element() <= margin
    }
}
pub fn platforms() -> Vec<Slab> {
    use Tile::*;
    let mut list = Vec::new();
    let mut put = |east, height, south, width, depth, kind| {
        list.push(Slab {
            at: vec3(east, height, south),
            size: vec2(width, depth),
            kind,
        })
    };
    put(0., 3., 48., 5., 20., Dock);
    put(-42.5, 3., 0., 7., 4., Plank);
    put(-50., 3., 0., 8., 2.45, Board);
    put(-56., 3., 0., 4., 4., Plank);
    put(-61.8, 3., -1.5, 11.6, 15., Grass);
    put(-59., 12., -2., 5.6, 1.7, Climb);
    put(-14., 10.2, -44.5, 7., 7., Climb);
    put(-14., 9.2, -68.5, 8., 6., Grass);
    put(-19., 13.2, -69., 3., 3.5, Climb);
    put(-14., 9.2, -72., 8., 1., Stone);
    put(-9.05, 3., -52., 2.05, 26., Rope);
    put(-10.75, 3., -64.25, 2.5, 2.5, Rope);
    put(53., 3., 8., 21., 3.2, Stone);
    put(65., 3., 8., 7., 6., Grass);
    put(64., 1.85, 13., 5., 4., Stone);
    put(53., 3.08, 5.6, 20., 1.8, Shortcut);
    for index in 0..3 {
        put(49. + index as f32 * 4.8, 1.9, 12., 2.9, 3., Reef);
    }
    put(5., 18., -7., 12., 12., Tower);
    put(5., 14.5, 0.5, 12., 3., Stone);
    for index in 0..8 {
        put(
            11.6 + index as f32 * 0.31,
            14.5 + (index + 1) as f32 * 0.4375,
            1. - index as f32 * 1.1,
            3.,
            1.25,
            Stone,
        );
    }
    put(12., 18., -8., 3., 2., Stone);
    list
}
pub fn land(point: Vec2) -> f32 {
    let distance = point.length();
    let rise = ((29. - distance) / 16.).clamp(0., 1.);
    3. + 1.5 * rise
        + rise * (1. - rise) * 4. * (point.x * 0.23).sin() * (point.y * 0.28).cos() * 1.42
}
pub fn shore(angle: f32) -> f32 {
    44. + 1.2 * (angle * 5.).sin() + 0.6 * (angle * 11.).cos()
}
pub fn base(point: Vec2) -> f32 {
    if point.length() <= shore(point.y.atan2(point.x)) {
        land(point)
    } else {
        -6.
    }
}
pub fn forward(yaw: f32) -> Vec2 {
    vec2(yaw.sin(), -yaw.cos())
}
pub fn bearing(vector: Vec2) -> f32 {
    vector.x.atan2(-vector.y)
}
pub fn angle_diff(angle: f32) -> f32 {
    (angle + TAU * 0.5).rem_euclid(TAU) - TAU * 0.5
}
pub fn between(first: Vec2, last: Vec2, point: Vec2) -> f32 {
    let delta = last - first;
    let scalar = (point - first).dot(delta) / delta.length_squared().max(0.001);
    point.distance(first + delta * scalar.clamp(0., 1.))
}
pub const HOUSES: [Vec3; 6] = [
    vec3(-9., 3., 37.),
    vec3(8., 3., 38.),
    vec3(-15., 3., 33.),
    vec3(13., 3., 32.),
    vec3(-5.4, 3., 34.),
    vec3(5.6, 3., 32.),
];
pub fn blocked(point: Vec2, altitude: f32) -> bool {
    (point.distance_squared(MILL.xz()) < 8.8 && altitude < 11.85)
        || (altitude < 7.
            && HOUSES
                .iter()
                .any(|house| (house.xz() - point).abs().max_element() < 2.25))
}
pub fn region(at: Vec3) -> usize {
    if at.x < -28. {
        1
    } else if at.z < -29. {
        2
    } else if at.x > 29. {
        3
    } else if at.z < 14. && at.x.abs() < 18. {
        4
    } else {
        0
    }
}
pub fn waypoints() -> [Vec2; 4] {
    [
        WHEELS[1].xz(),
        WHEELS[3].xz(),
        WHEELS[4].xz(),
        Vec2::new(0., 39.),
    ]
}
pub fn path_dist(point: Vec2) -> f32 {
    let mut dist = (point.length() - 31.).abs();
    for end in waypoints() {
        dist = dist.min(between(Vec2::new(1., 12.), end, point));
    }
    dist.min(between(vec2(5., 8.), vec2(1., 12.), point))
}
pub fn crab(index: usize, time: f32) -> Vec3 {
    vec3(
        51.4 + index as f32 * 2.45,
        3.,
        8. + 1.08 * (time * 1.9 + index as f32 * 2.1).sin(),
    )
}

pub fn sky_line(index: usize, progress: f32) -> Vec3 {
    let curve = (progress * std::f32::consts::PI).sin();
    let bend = if index == 1 {
        Vec3::NEG_X * 13.
    } else {
        Vec3::Z * 4.
    };
    BELLS[index].lerp(SAFE[6], progress) + (Vec3::Y * 12. + bend) * curve
}
