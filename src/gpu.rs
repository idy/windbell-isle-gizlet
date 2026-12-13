use crate::mesh::{Shape, Vertex};
use glam::{vec2, Mat4, Vec2, Vec3};
use raylib_sys::{self as gl, rlGlVersion, rlPixelFormat, rlShaderUniformDataType as Uniform};
use std::ffi::{CStr, CString};
use std::marker::PhantomData;
use std::mem::{offset_of, size_of, size_of_val};
use std::ptr;

const MAX_POSES: usize = 32;
const POSITION: u32 = gl::RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION;
const NORMAL: u32 = gl::RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL;
const COLOR: u32 = gl::RL_DEFAULT_SHADER_ATTRIB_LOCATION_COLOR;
const TEXCOORD: u32 = gl::RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD;

pub struct Model {
    array: u32,
    vertices: u32,
    elements: u32,
    count: i32,
    context: PhantomData<*mut ()>,
}

fn attributes() {
    let stride = size_of::<Vertex>() as i32;
    for (slot, size, format, offset) in [
        (POSITION, 3, gl::RL_FLOAT, offset_of!(Vertex, pos)),
        (TEXCOORD, 2, gl::RL_FLOAT, offset_of!(Vertex, uv)),
        (NORMAL, 3, gl::RL_FLOAT, offset_of!(Vertex, normal)),
        (COLOR, 4, gl::RL_UNSIGNED_BYTE, offset_of!(Vertex, rgba)),
    ] {
        unsafe {
            gl::rlSetVertexAttribute(
                slot,
                size,
                format as i32,
                slot == COLOR,
                stride,
                offset as i32,
            );
            gl::rlEnableVertexAttribute(slot);
        }
    }
}

impl Model {
    pub fn new(shape: &Shape) -> Self {
        let vertex_bytes = i32::try_from(size_of_val(shape.verts.as_slice())).unwrap();
        let index_bytes = i32::try_from(size_of_val(shape.indices.as_slice())).unwrap();
        assert!(shape
            .indices
            .iter()
            .all(|&index| usize::from(index) < shape.verts.len()));
        unsafe {
            assert!(gl::IsWindowReady());
            let array = gl::rlLoadVertexArray();
            if array != 0 {
                gl::rlEnableVertexArray(array);
            }
            let vertices = gl::rlLoadVertexBuffer(shape.verts.as_ptr().cast(), vertex_bytes, false);
            let elements =
                gl::rlLoadVertexBufferElement(shape.indices.as_ptr().cast(), index_bytes, false);
            if array != 0 {
                attributes();
                gl::rlDisableVertexArray();
            } else {
                gl::rlDisableVertexBufferElement();
            }
            gl::rlDisableVertexBuffer();
            Self {
                array,
                vertices,
                elements,
                count: shape.indices.len() as i32,
                context: PhantomData,
            }
        }
    }

    fn bind(&self) {
        unsafe {
            if self.array != 0 {
                gl::rlEnableVertexArray(self.array);
            } else {
                gl::rlEnableVertexBuffer(self.vertices);
                gl::rlEnableVertexBufferElement(self.elements);
                attributes();
            }
        }
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe {
            if !gl::IsWindowReady() {
                return;
            }
            if self.array != 0 {
                gl::rlUnloadVertexArray(self.array);
            }
            gl::rlUnloadVertexBuffer(self.vertices);
            gl::rlUnloadVertexBuffer(self.elements);
        }
    }
}

struct Paint(u32);

impl Paint {
    fn load(file: &CStr) -> Self {
        unsafe {
            let mut texture = gl::LoadTexture(file.as_ptr());
            assert_ne!(texture.id, 0, "Missing paint asset {file:?}");
            gl::GenTextureMipmaps(&mut texture);
            gl::SetTextureFilter(texture, gl::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32);
            gl::SetTextureWrap(texture, gl::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
            Self(texture.id)
        }
    }
    fn upload(size: usize, pixels: Vec<[u8; 4]>) -> Self {
        assert_eq!(pixels.len(), size * size);
        let width = size as i32;
        let format = rlPixelFormat::RL_PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32;
        unsafe {
            let texture = gl::rlLoadTexture(pixels.as_ptr().cast(), width, width, format, 1);
            assert_ne!(texture, 0);
            let mut levels = 1;
            gl::rlGenTextureMipmaps(texture, width, width, format, &mut levels);
            for (parameter, value) in [
                (
                    gl::RL_TEXTURE_MIN_FILTER,
                    gl::RL_TEXTURE_FILTER_LINEAR_MIP_NEAREST,
                ),
                (gl::RL_TEXTURE_MAG_FILTER, gl::RL_TEXTURE_FILTER_LINEAR),
                (gl::RL_TEXTURE_WRAP_S, gl::RL_TEXTURE_WRAP_REPEAT),
                (gl::RL_TEXTURE_WRAP_T, gl::RL_TEXTURE_WRAP_REPEAT),
            ] {
                gl::rlTextureParameters(texture, parameter as i32, value as i32);
            }
            Self(texture)
        }
    }
}

impl Drop for Paint {
    fn drop(&mut self) {
        unsafe {
            if gl::IsWindowReady() {
                gl::rlUnloadTexture(self.0);
            }
        }
    }
}

struct Program {
    id: u32,
    gaze: i32,
    emotion: i32,
    contours: i32,
    sunlight: i32,
    view_projection: i32,
    poses: i32,
    joints: i32,
    rigged: i32,
    mode: i32,
    camera_time: i32,
    evening: i32,
    desktop: bool,
    instanced: bool,
}

impl Program {
    fn new() -> Self {
        let version = unsafe { gl::rlGetVersion() };
        let desktop = version < rlGlVersion::RL_OPENGL_ES_20 as i32;
        let instanced = version != rlGlVersion::RL_OPENGL_ES_20 as i32;
        let source = |body: &str, precision: &str| {
            let header = if desktop {
                "#version 330 core"
            } else if instanced {
                "#version 300 es"
            } else {
                "#version 100"
            };
            CString::new(format!(
                "{header}\nprecision {precision} float;\nprecision mediump int;\n{body}"
            ))
            .unwrap()
        };
        let vertex = source(include_str!("shaders/isle.vert"), "highp");
        let fragment = source(
            concat!(
                include_str!("shaders/face.glsl"),
                "\n",
                include_str!("shaders/isle.frag")
            ),
            "mediump",
        );
        unsafe {
            let id = gl::rlLoadShaderProgram(vertex.as_ptr(), fragment.as_ptr());
            assert!(
                id != 0 && id != gl::rlGetShaderIdDefault(),
                "Windbell shader failed to link"
            );
            let location = |name: &CStr| gl::rlGetLocationUniform(id, name.as_ptr());
            Self {
                id,
                gaze: location(c"gaze"),
                emotion: location(c"emotion"),
                contours: location(c"contours[0]"),
                view_projection: location(c"viewProjection"),
                sunlight: location(c"sunlight"),
                poses: location(c"poses[0]"),
                joints: location(c"joints[0]"),
                rigged: location(c"rigged"),
                mode: location(c"mode"),
                camera_time: location(c"cameraTime"),
                evening: location(c"evening"),
                desktop,
                instanced,
            }
        }
    }

    fn matrices(&self, location: i32, values: &[Mat4]) {
        let mut transposed;
        let matrices = if self.desktop {
            transposed = [Mat4::ZERO; MAX_POSES];
            for (target, source) in transposed.iter_mut().zip(values) {
                *target = source.transpose();
            }
            &transposed[..values.len()]
        } else {
            values
        };
        unsafe {
            gl::rlSetUniformMatrices(location, matrices.as_ptr().cast(), matrices.len() as i32);
        }
    }

    fn integer(location: i32, value: i32) {
        unsafe {
            gl::rlSetUniform(
                location,
                ptr::from_ref(&value).cast(),
                Uniform::RL_SHADER_UNIFORM_INT as i32,
                1,
            );
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe {
            if gl::IsWindowReady() && self.id != 0 && self.id != gl::rlGetShaderIdDefault() {
                gl::rlUnloadShaderProgram(self.id);
            }
        }
    }
}

pub struct Batch {
    shader: Program,
    sky: Paint,
    water: Paint,
    coast: Paint,
    grove: Paint,
    courier: Paint,
    minnow: Paint,
    skipper: Paint,
    sunlight: Paint,
    texture: u32,
    vertices: u32,
    mode: i32,
    rigged: bool,
    active: bool,
    context: PhantomData<*mut ()>,
}

impl Batch {
    pub fn new(light: crate::sun::LightMap) -> Self {
        unsafe {
            assert!(gl::IsWindowReady());
            gl::rlActiveTextureSlot(0);
        }
        Self {
            shader: Program::new(),
            sky: Paint::load(c"assets/paint/clouds.png"),
            water: water(),
            coast: Paint::load(c"assets/paint/coast.png"),
            grove: Paint::load(c"assets/paint/grove.png"),
            courier: Paint::load(c"assets/paint/courier.png"),
            minnow: Paint::load(c"assets/paint/minnow.png"),
            skipper: Paint::load(c"assets/paint/skipper.png"),
            sunlight: Paint(light.upload()),
            texture: 0,
            vertices: 0,
            mode: -1,
            rigged: false,
            active: false,
            context: PhantomData,
        }
    }

    pub fn begin(&mut self, view_projection: Mat4, eye: Vec3, time: f32, evening: f32) {
        let camera = eye.extend(time);
        unsafe {
            gl::rlDrawRenderBatchActive();
            gl::rlDisableBackfaceCulling();
            gl::rlDisableColorBlend();
            gl::rlEnableDepthTest();
            gl::rlEnableDepthMask();
            gl::rlEnableShader(self.shader.id);
            gl::rlActiveTextureSlot(1);
            gl::rlEnableTexture(self.sunlight.0);
            Program::integer(self.shader.sunlight, 1);
            gl::rlActiveTextureSlot(0);
            self.texture = gl::rlGetTextureIdDefault();
            gl::rlEnableTexture(self.texture);
            gl::rlSetUniform(
                self.shader.camera_time,
                ptr::from_ref(&camera).cast(),
                Uniform::RL_SHADER_UNIFORM_VEC4 as i32,
                1,
            );
            gl::rlSetUniform(
                self.shader.evening,
                ptr::from_ref(&evening).cast(),
                Uniform::RL_SHADER_UNIFORM_FLOAT as i32,
                1,
            );
        }
        self.shader
            .matrices(self.shader.view_projection, &[view_projection]);
        self.vertices = 0;
        self.active = true;
    }

    pub fn expression(&self, face: &crate::expression::Expression) {
        unsafe {
            gl::rlSetUniform(
                self.shader.contours,
                face.contours.as_ptr().cast(),
                Uniform::RL_SHADER_UNIFORM_VEC4 as i32,
                6,
            );
        }
        for (slot, value) in [
            (self.shader.gaze, &face.gaze),
            (self.shader.emotion, &face.emotion),
        ] {
            unsafe {
                gl::rlSetUniform(
                    slot,
                    value.as_ptr().cast(),
                    Uniform::RL_SHADER_UNIFORM_VEC4 as i32,
                    1,
                );
            }
        }
    }

    pub fn calls(&self, count: usize) -> usize {
        if self.shader.instanced {
            count.div_ceil(MAX_POSES)
        } else {
            count
        }
    }

    pub fn draw(&mut self, model: &Model, poses: &[Mat4], skin: Option<&[Mat4; 15]>, mode: i32) {
        if poses.is_empty() || model.count == 0 {
            return;
        }
        debug_assert!(self.active);
        if self.vertices != model.vertices {
            model.bind();
            self.vertices = model.vertices;
        }
        if self.mode != mode {
            Program::integer(self.shader.mode, mode);
            self.mode = mode;
        }
        let texture = match mode {
            2 | 3 => self.water.0,
            4 => self.sky.0,
            0 | 7 | 9 | 10 => self.coast.0,
            8 => self.grove.0,
            11 => self.courier.0,
            12 => self.minnow.0,
            13 => self.skipper.0,
            _ => self.texture,
        };
        if self.texture != texture {
            unsafe { gl::rlEnableTexture(texture) }
            self.texture = texture;
        }
        if self.rigged != skin.is_some() {
            self.rigged = skin.is_some();
            Program::integer(self.shader.rigged, self.rigged as i32);
        }
        if let Some(joints) = skin {
            self.shader.matrices(self.shader.joints, joints);
        }
        if mode == 9 {
            unsafe {
                gl::rlEnableColorBlend();
                gl::rlDisableDepthMask();
            }
        }
        if self.shader.instanced {
            for instances in poses.chunks(MAX_POSES) {
                self.shader.matrices(self.shader.poses, instances);
                unsafe {
                    gl::rlDrawVertexArrayElementsInstanced(
                        0,
                        model.count,
                        ptr::null(),
                        instances.len() as i32,
                    );
                }
            }
        } else {
            for pose in poses {
                self.shader
                    .matrices(self.shader.poses, std::slice::from_ref(pose));
                unsafe { gl::rlDrawVertexArrayElements(0, model.count, ptr::null()) }
            }
        }
        if mode == 9 {
            unsafe {
                gl::rlDisableColorBlend();
                gl::rlEnableDepthMask();
            }
        }
    }

    pub fn end(&mut self) {
        if !self.active {
            return;
        }
        unsafe {
            gl::rlDisableVertexArray();
            if !self.shader.instanced {
                gl::rlDisableVertexBuffer();
                gl::rlDisableVertexBufferElement();
                for slot in [POSITION, NORMAL, COLOR, TEXCOORD] {
                    gl::rlDisableVertexAttribute(slot);
                }
            }
            gl::rlDisableTexture();
            gl::rlActiveTextureSlot(1);
            gl::rlDisableTexture();
            gl::rlActiveTextureSlot(0);
            gl::rlDisableShader();
            gl::rlDisableDepthTest();
            gl::rlEnableBackfaceCulling();
            gl::rlEnableColorBlend();
        }
        self.active = false;
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        if unsafe { gl::IsWindowReady() } {
            self.end();
        }
    }
}

struct Brush {
    size: usize,
    pixels: Vec<[u8; 4]>,
    seed: u32,
}

impl Brush {
    fn new(size: usize, color: [u8; 4]) -> Self {
        Self {
            size,
            pixels: vec![color; size * size],
            seed: 0x7b3eac59,
        }
    }

    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0
    }

    fn point(&mut self) -> Vec2 {
        vec2(self.random(), self.random()) * self.size as f32
    }

    fn stroke(
        &mut self,
        center: Vec2,
        axis: Vec2,
        width: f32,
        shade: impl Fn(&mut [u8; 4], Vec2, f32),
    ) {
        let side = axis.normalize().perp() * width;
        let bounds = (axis.abs() + side.abs()).ceil().as_ivec2();
        let along = axis / axis.length_squared();
        let across = side / side.length_squared();
        let origin = center.as_ivec2();
        let mask = self.size - 1;
        for row in origin.y - bounds.y..=origin.y + bounds.y {
            let start = (row as usize & mask) * self.size;
            for column in origin.x - bounds.x..=origin.x + bounds.x {
                let delta = vec2(column as f32, row as f32) - center;
                let local = vec2(delta.dot(along), delta.dot(across));
                let weight = 1.0 - local.length_squared();
                if weight > 0.0 {
                    shade(
                        &mut self.pixels[start + (column as usize & mask)],
                        local,
                        weight,
                    );
                }
            }
        }
    }

    fn finish(self) -> Paint {
        Paint::upload(self.size, self.pixels)
    }
}

fn water() -> Paint {
    let mut waves = Brush::new(256, [124, 0, 152, 0]);
    for (count, scale) in [(180, 23.0), (425, 8.0)] {
        for _ in 0..count {
            let center = waves.point();
            let axis = vec2(1.0, waves.random() * 0.86 - 0.43) * scale;
            let width = scale * (0.21 + 0.28 * waves.random());
            let tone = 28.0 + 205.0 * waves.random();
            waves.stroke(center, axis, width, |pixel, _, weight| {
                let base = f32::from(pixel[0]);
                pixel[0] = (base + (tone - base) * (weight * 4.0).min(0.86)) as u8;
            });
        }
    }
    for _ in 0..63 {
        let mut center = waves.point();
        let extent = 1.6 + waves.random() * 5.0;
        for part in 0..4 {
            let axis = vec2(1.0, waves.random() * 0.65 - 0.325) * extent;
            let width = if part == 1 { 1.45 } else { 0.74 };
            waves.stroke(center + axis, axis, width, |pixel, _, weight| {
                pixel[1] = pixel[1].max((weight * 390.0) as u8);
            });
            center += axis * 1.85;
        }
    }
    for (count, width) in [(108, 16.0), (98, 6.0), (64, 1.8)] {
        for _ in 0..count {
            let center = waves.point();
            let axis = vec2(waves.random() * 6.0 - 3.0, 22.0 + waves.random() * 76.0);
            let tone = (waves.random() * 278.0) as u8;
            waves.stroke(center, axis, width, |pixel, _, weight| {
                if width > 2.0 {
                    pixel[2] = tone;
                } else {
                    pixel[3] = (weight * 335.0) as u8;
                }
            });
        }
    }
    waves.finish()
}
