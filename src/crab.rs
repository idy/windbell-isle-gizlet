use glam::{vec3, Mat4, Vec3};
use std::f32::consts::TAU;

pub(crate) const CLAW: usize = 1;
pub(crate) const PINCER: usize = 3;
pub(crate) const EYE: usize = 5;
pub(crate) const FOOT: usize = 7;
pub(crate) const MOUTH: usize = 13;
pub(crate) const FLOWER: usize = 14;

pub(crate) fn leg(side: f32, index: usize) -> [Vec3; 3] {
    let reach = [0.647, 0.733, 0.624][index];
    let depth = 0.204 - 0.243 * index as f32;
    [
        vec3(0.283 * side, 0.236, depth * 0.53),
        vec3((reach - 0.087) * side, 0.271, depth),
        vec3(reach * side, 0., depth * 1.436),
    ]
}

pub(crate) fn pivots() -> [Vec3; 15] {
    let mut joints = [Vec3::ZERO; 15];
    joints[0] = vec3(0., 0.28, 0.);
    for (slot, side) in [-1., 1.].into_iter().enumerate() {
        joints[CLAW + slot] = vec3(side * 0.372, 0.227, 0.19);
        joints[PINCER + slot] = vec3(side * 0.449, 0.325, 0.59);
        joints[EYE + slot] = vec3(side * 0.122, 0.352, 0.448);
        for index in 0..3 {
            joints[FOOT + slot * 3 + index] = leg(side, index)[2];
        }
    }
    joints[MOUTH] = vec3(0., 0.237, 0.463);
    joints[FLOWER] = vec3(0.118, 0.955, 0.128);
    joints
}

fn around(pivot: Vec3, rotation: Mat4) -> Mat4 {
    Mat4::from_translation(pivot - rotation.transform_vector3(pivot)) * rotation
}

fn ease(value: f32) -> f32 {
    let amount = value.clamp(0., 1.);
    amount * amount * (3. - 2. * amount)
}

fn gesture(age: f32, rise: f32, release: f32, fall: f32) -> f32 {
    ease(age / rise) * ease((release + fall - age) / fall)
}

fn sidestep(toe: Vec3, side: f32, index: usize, stride: f32, travel: f32) -> Mat4 {
    let rank = 1. - index as f32;
    let group = if index == 1 { -side } else { side };
    let (swing, reach) = (stride + 0.28 * rank).sin_cos();
    let lift = (group * swing).max(0.).powi(2);
    let slide = -0.111 * group * reach * travel;
    let offset = vec3(
        slide + side * 0.048 * lift,
        0.102 * lift,
        rank * 0.038 * lift,
    );
    let roll = Mat4::from_rotation_z(slide * 2.42 + side * 0.36 * lift);
    let tuck = Mat4::from_rotation_x(rank * 0.24 * lift);
    Mat4::from_translation(offset) * around(toe, roll * tuck)
}

fn kick(side: f32, index: usize, time: f32) -> Mat4 {
    let hip = leg(side, index)[0];
    let phase = time * 15.7 + side * 1.42 + index as f32 * 2.59;
    let swing = (phase + 0.47 * (time * 5.2).sin()).sin();
    let flick = Mat4::from_rotation_x(0.39 * (phase - 0.83).cos());
    around(
        hip,
        Mat4::from_rotation_z(side * (0.56 * swing - 0.32)) * flick,
    )
}

pub fn pose(time: f32, flipped: bool) -> [Mat4; 15] {
    let joints = pivots();
    let mut bones = [Mat4::IDENTITY; 15];
    let patrol = time * 1.9;
    let stride = patrol * 6.;
    let cycle = time.rem_euclid(TAU / 1.9);
    let ready = gesture(cycle - 0.46, 0.18, 0.21, 0.16);
    let warning = gesture(cycle - 0.65, 0.28, 1.05, 0.36);
    let snap =
        gesture(cycle - 1.01, 0.076, 0.143, 0.16) + gesture(cycle - 1.46, 0.072, 0.181, 0.21);
    let breath = (time * 3.72).sin();
    let sway = (time * 4.91).sin();
    let body = if flipped {
        let rock = 0.107 * (time * 8.8).sin() + 0.031 * sway;
        around(vec3(0.068, 0.9966, 0.), Mat4::from_rotation_z(rock))
    } else {
        let rise = 0.018 + 0.012 * breath + 0.023 * stride.sin().powi(2) + 0.043 * warning
            - 0.039 * ready
            - 0.018 * snap;
        let bank = 0.037 * stride.cos() + 0.043 * patrol.sin();
        let nod = 0.055 * ready - 0.065 * warning + 0.081 * snap;
        Mat4::from_translation(vec3(0.018 * stride.sin(), rise, 0.018 * snap))
            * around(
                joints[0],
                Mat4::from_rotation_z(bank) * Mat4::from_rotation_x(nod),
            )
    };
    bones[0] = body;
    let blink = if flipped {
        0.43 + 0.54 * gesture(time.rem_euclid(1.19) - 0.31, 0.071, 0.3, 0.18)
    } else {
        gesture(cycle - 0.51, 0.066, 0.116, 0.101)
            + gesture(time.rem_euclid(2. * TAU / 1.9) - 2.57, 0.068, 0.13, 0.117)
    };
    for (slot, side) in [-1., 1.].into_iter().enumerate() {
        let (raise, open, pinch) = if flipped {
            let flail = (time * 10.7 + side * 1.29).sin();
            (
                0.31 + 0.54 * flail,
                0.62 + 0.31 * flail,
                0.44 + 0.41 * flail,
            )
        } else {
            let wave = side * sway;
            let raise = 0.14 + 0.085 * wave + 0.91 * warning - 0.11 * ready - 0.19 * snap;
            (
                raise,
                0.16 + 0.51 * warning + 0.11 * wave,
                snap - 0.13 * warning,
            )
        };
        let claw = body
            * Mat4::from_translation(vec3(side * 0.036, 0.079, 0.023) * raise)
            * around(
                joints[CLAW + slot],
                Mat4::from_rotation_y(side * 0.33 * open)
                    * Mat4::from_rotation_x(-0.68 * raise)
                    * Mat4::from_rotation_z(-side * 0.18 * raise),
            );
        bones[CLAW + slot] = claw;
        bones[PINCER + slot] = claw
            * around(
                joints[PINCER + slot],
                Mat4::from_rotation_z(-side * 0.82 * pinch),
            );
        let squint = Mat4::from_scale(vec3(
            1. + 0.09 * blink,
            1. - 0.89 * blink,
            1. - 0.61 * blink,
        ));
        let tilt = if flipped { -0.21 } else { 0.13 * warning };
        bones[EYE + slot] = body
            * Mat4::from_translation(vec3(0.009 * patrol.cos(), -0.006 * blink, 0.006 * blink))
            * around(
                joints[EYE + slot],
                Mat4::from_rotation_z(side * tilt) * squint,
            );
        for index in 0..3 {
            let joint = FOOT + slot * 3 + index;
            bones[joint] = if flipped {
                body * kick(side, index, time)
            } else {
                sidestep(joints[joint], side, index, stride, patrol.cos())
            };
        }
    }
    let gape = if flipped {
        1.67 + 0.26 * sway
    } else {
        1. + 0.85 * snap
    };
    bones[MOUTH] = body * around(joints[MOUTH], Mat4::from_scale(vec3(1., gape, 1.)));
    let petals = if flipped {
        Mat4::from_rotation_x(-0.84 + 0.1 * breath)
    } else {
        Mat4::from_rotation_z(0.24 * (stride - 0.8).sin() + 0.17 * sway)
            * Mat4::from_rotation_x(0.25 * snap)
    };
    bones[FLOWER] = body * around(joints[FLOWER], petals);
    bones
}
