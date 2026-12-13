use glam::{vec3, Mat4, Vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub rgba: [u8; 4],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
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
        let varying = colors.iter().any(|color| color != &colors[0])
            && colors.iter().all(|color| color[3] == 0);
        let [red, green, blue, _] = colors[0];
        let surface = if green > red && green > blue {
            201
        } else if red > green.saturating_add(30) && green > blue.saturating_add(28) {
            202
        } else if red > 204 && green > 177 && blue < 190 {
            204
        } else if red.abs_diff(green) < 39 && blue.abs_diff(red) < 60 {
            203
        } else {
            200
        };
        for (index, point) in points.iter().enumerate() {
            let mut rgba = colors[index % colors.len()];
            if varying {
                rgba[3] = surface;
            }
            self.verts.push(Vertex {
                pos: point.to_array(),
                rgba,
                normal,
                uv: [0.; 2],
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
                uv: vertex.uv,
            }
        }));
        self.indices
            .extend(other.indices.iter().map(|index| index + base));
    }
    pub fn courier(lite: bool) -> Self {
        Self::actor("courier", lite)
    }
    pub fn actor(name: &str, lite: bool) -> Self {
        let suffix = if lite { "" } else { "-hd" };
        let bytes =
            std::fs::read(format!("assets/models/{name}{suffix}.mesh")).expect("actor mesh");
        let mut source = bytes.as_slice();
        let mut shape = Self::default();
        let read = |stream: &mut &[u8]| {
            let (bytes, rest) = stream.split_at(4);
            *stream = rest;
            u32::from_le_bytes(bytes.try_into().unwrap())
        };
        let bones = read(&mut source) as usize;
        for pivot in &mut shape.joints[..bones] {
            *pivot = Vec3::from_array(std::array::from_fn(|_| f32::from_bits(read(&mut source))));
        }
        let count = read(&mut source) as usize;
        assert_eq!(source.len(), count * 21);
        assert!(count.is_multiple_of(3));
        for _ in 0..count / 3 {
            let mut uv = [[0.; 2]; 3];
            let mut bones = [[255; 4]; 3];
            let points: [Vec3; 3] = std::array::from_fn(|index| {
                let point =
                    Vec3::from_array(std::array::from_fn(|_| f32::from_bits(read(&mut source))));
                uv[index] = std::array::from_fn(|_| f32::from_bits(read(&mut source)));
                bones[index][3] = source[0];
                source = &source[1..];
                point
            });
            let start = shape.verts.len();
            shape.face(&points, &bones);
            for (vertex, coord) in shape.verts[start..].iter_mut().zip(uv) {
                vertex.uv = coord;
                if name != "courier" {
                    continue;
                }
                let [east, height, _] = vertex.pos;
                let joint = vertex.rgba[3];
                let blend = |low: f32, high: f32| ((height - low) / (high - low)).clamp(0., 1.);
                let (primary, second, weight) = match joint {
                    0 if height > 0.58 => (0, 12, blend(0.58, 0.76)),
                    0 => (13, 0, blend(0.49, 0.58)),
                    2 | 3 => (joint, joint + 8, 1. - blend(0.626, 0.72)),
                    4 | 5 if height > 0.45 => (joint, 13, blend(0.45, 0.551)),
                    4 | 5 => (joint, joint + 4, 1. - blend(0.286, 0.372)),
                    8 | 9 => (joint - 4, joint, 1. - blend(0.286, 0.372)),
                    6 => (6, 14, ((east - 0.19) / 0.127).clamp(0., 1.)),
                    _ => (joint, joint, 0.),
                };
                vertex.rgba = [second, (weight * 255.).round() as u8, joint, primary];
            }
        }
        shape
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
