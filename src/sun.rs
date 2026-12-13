use crate::{landscape::Plant, mesh::Shape, scenery::seed};
use glam::{vec2, vec3, Vec2, Vec3, Vec3Swizzles};

const SIDE: usize = if cfg!(feature = "gizlet-os") {
    1024
} else {
    2048
};

pub struct LightMap {
    depth: Vec<u8>,
}

fn project(point: Vec3) -> Vec2 {
    (point.xz() + vec2(0.62, -0.39) * point.y + Vec2::splat(90.)) * (SIDE as f32 / 180.)
}
impl LightMap {
    pub fn new() -> Self {
        Self {
            depth: vec![0; SIDE * SIDE],
        }
    }
    fn triangle(&mut self, vertices: [Vec3; 3]) {
        let [start, next, end] = vertices.map(project);
        let edge = next - start;
        let other = end - start;
        let area = edge.perp_dot(other);
        if area.abs() < 0.12 {
            return;
        }
        let lower = start.min(next).min(end).floor().max(Vec2::ZERO).as_uvec2();
        let upper = start
            .max(next)
            .max(end)
            .ceil()
            .min(Vec2::splat(SIDE as f32))
            .as_uvec2();
        let coeff = other.perp() / (-area);
        let scalar = edge.perp() / area;
        let [low, mid, high] = vertices.map(|point| point.y * 8.);
        for row in lower.y..upper.y {
            for col in lower.x..upper.x {
                let offset = vec2(col as f32 + 0.5, row as f32 + 0.5) - start;
                let along = offset.dot(coeff);
                let across = offset.dot(scalar);
                if along >= 0. && across >= 0. && along + across <= 1. {
                    let value = low + along * (mid - low) + across * (high - low);
                    let pixel = &mut self.depth[row as usize * SIDE + col as usize];
                    *pixel = (*pixel).max(value as u8);
                }
            }
        }
    }
    pub fn add(&mut self, shape: &Shape) {
        for indices in shape.indices.as_chunks::<3>().0 {
            self.triangle(indices.map(|index| Vec3::from_array(shape.verts[index as usize].pos)));
        }
    }
    pub fn foliage(&mut self, plants: &[Plant]) {
        for (index, plant) in plants.iter().enumerate() {
            let height = plant.height;
            let wide = plant.width.abs();
            if plant.tile > 2 {
                continue;
            }
            let mut shadow = Shape::default();
            if plant.tile < 2 {
                shadow.beam(plant.at, plant.at + Vec3::Y * height * 0.65, 0.19, 0);
            }
            let crown = plant.at + Vec3::Y * height * if plant.tile < 2 { 0.64 } else { 0.26 };
            for step in 0..12 {
                let angle = step as f32 * 0.524;
                let span = wide * (0.122 + 0.093 * seed(index * 12 + step));
                shadow.gem(
                    crown
                        + vec3(
                            angle.cos() * wide * 0.235,
                            seed(index + step) * 0.31,
                            angle.sin() * wide * 0.155,
                        ),
                    vec3(span, 0.25, span),
                    5,
                    0,
                );
            }
            self.add(&shadow);
        }
    }
    pub fn upload(self) -> u32 {
        use raylib_sys as gl;
        unsafe {
            let id = gl::rlLoadTexture(
                self.depth.as_ptr().cast(),
                SIDE as i32,
                SIDE as i32,
                gl::rlPixelFormat::RL_PIXELFORMAT_UNCOMPRESSED_GRAYSCALE as i32,
                1,
            );
            assert_ne!(id, 0);
            for param in [gl::RL_TEXTURE_MIN_FILTER, gl::RL_TEXTURE_MAG_FILTER] {
                gl::rlTextureParameters(id, param as i32, gl::RL_TEXTURE_FILTER_LINEAR as i32);
            }
            id
        }
    }
}
