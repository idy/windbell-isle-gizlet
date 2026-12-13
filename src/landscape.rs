use crate::{
    mesh::{ring, Shape},
    scenery::{flora, seed},
    world::*,
};
use glam::{vec3, Mat4, Vec3, Vec3Swizzles};
use std::f32::consts::PI;

pub fn horizon() -> Shape {
    let mut dome = Shape::default();
    let bands = [
        -1.571, -0.3, -0.045, 0.0, 0.13, 0.31, 0.54, 0.74, 0.97, 1.571,
    ];
    for column in 0..48 {
        for pair in bands.windows(2) {
            let mut colors = [[0; 4]; 4];
            let vertices: [Vec3; 4] = std::array::from_fn(|index| {
                let longitude = (column + usize::from(index == 1 || index == 2)) as f32 / 24.;
                let angle = longitude * PI + 0.36;
                let tilt: f32 = pair[usize::from(index > 1)];
                let mystic = (longitude - 1.).abs();
                let height = (0.875 - tilt * 0.98).clamp(0.006, 0.993);
                colors[index] = [(mystic * 255.) as u8, (height * 255.) as u8, 0, 0];
                (ring(angle) * tilt.cos() + Vec3::Y * tilt.sin()) * 240.
            });
            dome.face(&vertices, &colors);
        }
    }
    dome
}

pub fn leaf_card() -> Shape {
    let mut card = Shape::default();
    card.face(
        &[
            vec3(-0.5, 0., 0.),
            vec3(0.5, 0., 0.),
            vec3(0.5, 1., 0.),
            vec3(-0.5, 1., 0.),
        ],
        &[
            [0, 255, 0, 0],
            [255, 255, 0, 0],
            [255, 0, 0, 0],
            [0, 0, 0, 0],
        ],
    );
    card
}

pub struct Plant {
    pub at: Vec3,
    pub width: f32,
    pub height: f32,
    pub tile: u8,
    pub tint: f32,
}
impl Plant {
    pub fn matrix(&self, yaw: f32) -> Mat4 {
        let anchor = if self.tile == 1 {
            0.286
        } else if self.tile == 0 {
            0.265
        } else {
            0.
        };
        let mut transform = Mat4::from_translation(self.at)
            * Mat4::from_rotation_y(-yaw)
            * Mat4::from_scale(vec3(self.width, self.height, 1.))
            * Mat4::from_translation(Vec3::X * anchor);
        transform.x_axis.w = self.tile as f32;
        transform.y_axis.w = self.tint;
        transform
    }
}
pub fn grove() -> Vec<Plant> {
    let mut plants = Vec::new();
    let mut place = |point: Vec3, tile: u8, scale: f32, id: usize| {
        let side = if id % 3 == 1 { -1. } else { 1. };
        let span = if tile == 1 {
            1.3
        } else if tile == 2 {
            1.42
        } else {
            1.
        };
        let base = match tile {
            0 => 0.064,
            1 => 0.176,
            2 => 0.105,
            _ => 0.043,
        };
        plants.push(Plant {
            at: point - Vec3::Y * base * scale,
            width: scale * side * span,
            height: scale,
            tile,
            tint: 0.095 - seed(id) * 0.18,
        });
    };
    for (index, point) in [
        vec3(-12., 3., 39.),
        vec3(-3.7, 3., 36.4),
        vec3(11.6, 3., 36.),
        vec3(14., 3., 38.8),
        vec3(3.1, 3., 37.3),
        vec3(8.8, 3., 30.),
        vec3(-5., 3., 29.),
        vec3(-17., 3., 37.),
        vec3(-65., 3., 2.7),
        vec3(-58., 3., 3.3),
        vec3(-64., 3., -5.9),
        vec3(-19.9, 13.2, -68.35),
        vec3(-7., 10.8, -66.3),
        vec3(-19.6, 7.7, -45.3),
        vec3(67., 3., 5.7),
        vec3(66.7, 3., 10.2),
        vec3(-0.1, 18., -11.5),
        vec3(10., 18., -9.8),
    ]
    .into_iter()
    .enumerate()
    {
        place(
            point,
            u8::from(index % 3 == 2 || index >= 10),
            4.75 + seed(index + 36) * 2.1,
            index,
        );
    }
    for (index, point) in flora().into_iter().enumerate() {
        if point.z < -35. && (point.x + 14.).abs() < 5. {
            continue;
        }
        place(
            point + Vec3::Y * 0.18,
            u8::from(index % 4 == 0),
            4.4 + seed(index + 6) * 4.6,
            index,
        );
    }
    for (index, center) in [
        vec3(-60., 3., 2.5),
        vec3(-57., 3., -1.2),
        vec3(-56.9, 3., 2.75),
        vec3(-16.6, 9.2, -66.5),
        vec3(-11.25, 9.2, -66.5),
        vec3(-19.8, 13.2, -69.),
        vec3(64., 3., 6.21),
        vec3(66.8, 3., 10.),
        vec3(64., 4.54, 13.6),
        vec3(1., 18., -3.),
        vec3(8., 18., -9.),
        vec3(2.4, 4.5, 3.),
        vec3(4., 3., 39.5),
        vec3(-4., 3., 40.),
        vec3(10., 3., 40.),
        vec3(-8., 3., 39.5),
        vec3(-41., 3., 3.),
        vec3(-42., 3., -2.8),
        vec3(43., 3., 5.),
        vec3(41., 3., 10.6),
    ]
    .into_iter()
    .enumerate()
    {
        for ordinal in 0..5 {
            let key = index * 5 + ordinal;
            let spot = center + ring(ordinal as f32 * 1.27) * (0.32 + seed(key + 49) * 0.85);
            if ordinal == 0 {
                place(spot, 2, 1.21 + seed(key) * 0.77, key)
            } else {
                place(spot, 3, 0.6 + seed(key) * 0.47, key)
            }
        }
    }
    for index in 0..620 {
        let point = ring(seed(index + 55) * PI * 2.).xz() * seed(index + 626).sqrt() * 43.;
        if path_dist(point) < 1.74 || blocked(point, 2.) || point.distance(SPIRE.xz()) < 10. {
            continue;
        }
        let spot = vec3(point.x, land(point), point.y);
        let bush = index % 6 == 0;
        place(
            spot,
            if bush { 2 } else { 3 },
            if bush { 1.35 } else { 0.48 } + seed(index + 4) * 0.62,
            index,
        );
    }
    plants
}
