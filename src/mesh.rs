use glam::{vec3, Mat4, Vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub rgba: [u8; 4],
    pub normal: [f32; 3],
}

pub fn rgb(color: u32) -> [u8; 4] {
    [(color >> 16) as u8, (color >> 8) as u8, color as u8, 0]
}

#[derive(Default)]
pub struct Shape {
    pub verts: Vec<Vertex>,
    pub indices: Vec<u16>,
    pub joints: [Vec3; 15],
}
pub fn ring(angle: f32) -> Vec3 {
    vec3(angle.cos(), 0., angle.sin())
}
impl Shape {
    pub fn face(&mut self, points: &[Vec3], colors: &[[u8; 4]]) {
        let base = u16::try_from(self.verts.len()).unwrap();
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize_or_zero()
            .to_array();
        for (index, point) in points.iter().enumerate() {
            self.verts.push(Vertex {
                pos: point.to_array(),
                rgba: colors[index % colors.len()],
                normal,
            });
        }
        self.indices.extend([base, base + 1, base + 2]);
        if points.len() == 4 {
            self.indices.extend([base, base + 2, base + 3])
        }
    }
    pub fn tri(&mut self, first: Vec3, second: Vec3, third: Vec3, color: u32) {
        self.face(&[first, second, third], &[rgb(color)])
    }
    pub fn quad(&mut self, first: Vec3, second: Vec3, third: Vec3, last: Vec3, color: u32) {
        self.face(&[first, second, third, last], &[rgb(color)])
    }
    fn prism(&mut self, center: Vec3, right: Vec3, up: Vec3, front: Vec3, color: u32) {
        for (normal, side, height) in [(right, up, front), (up, front, right), (front, right, up)] {
            for sign in [-1., 1.] {
                let base = center + normal * sign;
                let width = side * sign;
                self.quad(
                    base - width - height,
                    base + width - height,
                    base + width + height,
                    base - width + height,
                    color,
                );
            }
        }
    }
    pub fn block(&mut self, center: Vec3, size: Vec3, color: u32) {
        self.prism(
            center,
            Vec3::X * size.x * 0.5,
            Vec3::Y * size.y * 0.5,
            Vec3::Z * size.z * 0.5,
            color,
        );
    }
    pub fn beam(&mut self, from: Vec3, to: Vec3, width: f32, color: u32) {
        let dir = (to - from).normalize_or_zero();
        let axis = if dir.y.abs() > 0.97 { Vec3::X } else { Vec3::Y };
        let right = dir.cross(axis).normalize_or_zero() * width * 0.5;
        self.prism(
            (from + to) * 0.5,
            right,
            (to - from) * 0.5,
            right.cross(dir),
            color,
        );
    }
    pub fn frustum(
        &mut self,
        base: Vec3,
        height: f32,
        bottom_radius: f32,
        top_radius: f32,
        sides: usize,
        color: u32,
    ) {
        let top = base + Vec3::Y * height;
        for index in 0..sides {
            let radial = |step: usize| ring(TAU * step as f32 / sides as f32);
            let left = radial(index);
            let right = radial(index + 1);
            let bottom = base + left * bottom_radius;
            let below = base + right * bottom_radius;
            let high = top + left * top_radius;
            let above = top + right * top_radius;
            if bottom_radius > 0. {
                self.tri(base, bottom, below, color);
                self.tri(bottom, high, below, color);
            }
            if top_radius > 0. {
                self.tri(top, above, high, color);
                self.tri(above, below, high, color);
            }
        }
    }
    pub fn gem(&mut self, center: Vec3, radii: Vec3, sides: usize, color: u32) {
        for index in 0..sides {
            let left = center + ring(TAU * index as f32 / sides as f32) * radii;
            let right = center + ring(TAU * (index + 1) as f32 / sides as f32) * radii;
            self.tri(left, center + Vec3::Y * radii.y, right, color);
            self.tri(right, center - Vec3::Y * radii.y, left, color);
        }
    }
    pub fn append(&mut self, other: &Self, pose: Mat4) {
        let base = u16::try_from(self.verts.len()).unwrap();
        self.verts.extend(other.verts.iter().map(|vertex| {
            Vertex {
                pos: pose.transform_point3(vertex.pos.into()).to_array(),
                normal: pose
                    .transform_vector3(vertex.normal.into())
                    .normalize_or_zero()
                    .to_array(),
                rgba: vertex.rgba,
            }
        }));
        self.indices
            .extend(other.indices.iter().map(|index| index + base));
    }
    pub fn model(name: &str) -> Self {
        let bytes = std::fs::read(format!("assets/models/{name}.mesh")).expect("model data");
        let mut words = bytes.as_chunks::<4>().0.iter().copied();
        let mut next = || words.next().unwrap();
        let mut shape = Self::default();
        let count = u32::from_le_bytes(next()) as usize;
        for joint in &mut shape.joints[..count] {
            *joint = Vec3::from_array(std::array::from_fn(|_| f32::from_le_bytes(next())));
        }
        let vertices = u32::from_le_bytes(next());
        for _ in 0..vertices / 3 {
            let mut colors = [[0; 4]; 3];
            let points: [Vec3; 3] = std::array::from_fn(|index| {
                let point = Vec3::from_array(std::array::from_fn(|_| f32::from_le_bytes(next())));
                colors[index] = next();
                point
            });
            shape.face(&points, &colors);
        }
        shape
    }
}
