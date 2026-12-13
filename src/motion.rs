use crate::game::{Game, Screen, Story};
use crate::world::{angle_diff, forward, land};
use glam::{vec2, vec3, EulerRot, Mat4, Quat, Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::{PI, TAU};

pub struct Pose {
    pub bones: [Mat4; 15],
    pub model: Mat4,
    pub wing: Mat4,
}

#[derive(Default)]
pub struct Motion {
    clock: Option<f32>,
    position: Vec3,
    heading: f32,
    bank: f32,
    stride: f32,
    air: f32,
    climb: f32,
    glide: f32,
    lead: f32,
    velocity: f32,
    grounded: bool,
    landing: f32,
    impact: f32,
    draft: f32,
    trailing: f32,
    full: bool,
    pickup: f32,
    wind: Action,
    shove: Action,
    dodge: Action,
}

#[derive(Default)]
struct Action {
    timer: f32,
    age: f32,
}

impl Action {
    fn advance(&mut self, timer: f32, duration: f32, delta: f32) -> f32 {
        if delta.is_infinite() || timer > self.timer {
            self.age = duration - timer;
        } else {
            self.age += delta;
        }
        self.timer = timer;
        self.age
    }
}

fn ease(start: f32, end: f32, value: f32) -> f32 {
    let amount = ((value - start) / (end - start)).clamp(0., 1.);
    amount * amount * (3. - 2. * amount)
}

fn accent(age: f32, peak: f32, hold: f32, end: f32) -> f32 {
    ease(0., peak, age) * ease(end, hold, age)
}

fn rotate(angles: Vec3) -> Mat4 {
    Mat4::from_euler(EulerRot::YXZ, angles.y, angles.x, angles.z)
}

fn around(pivot: Vec3, rotation: Mat4) -> Mat4 {
    Mat4::from_translation(pivot - rotation.transform_vector3(pivot)) * rotation
}

struct Beat {
    time: f32,
    phase: f32,
    climb_phase: f32,
    swing: f32,
    stride: f32,
    acceleration: f32,
    breath: f32,
    sway: f32,
    fall: f32,
    land: f32,
    dash: f32,
    side: f32,
    brace: f32,
    push: f32,
    take: f32,
    cast: f32,
    boost: f32,
    reach: f32,
    listen: f32,
}

impl Motion {
    fn advance(&mut self, game: &Game, position: Vec3, sitting: bool, listen: f32) -> Beat {
        let time = game.clock;
        let delta = self
            .clock
            .map(|previous| time - previous)
            .filter(|elapsed| (0.0..=0.25).contains(elapsed))
            .filter(|_| self.position.distance_squared(position) < 4.)
            .unwrap_or(f32::INFINITY);
        let reset = delta.is_infinite();
        let follow =
            |value: f32, target: f32, rate: f32| target + (value - target) * (-rate * delta).exp();
        let hello = game.screen == Screen::Talk && game.story == Story::Hello;
        let facing = if sitting {
            0.
        } else if hello {
            0.42
        } else {
            game.facing
        };
        let turn = angle_diff(facing - self.heading);
        self.heading = facing - follow(turn, 0., 33.);
        self.bank = if reset {
            0.
        } else {
            follow(self.bank, (turn * 2.6).clamp(-1., 1.), 12.)
        };

        let moving = game.screen == Screen::Play && !sitting;
        let airborne = moving && !game.grounded;
        let running = moving && game.grounded && game.dash <= 0.;
        let pace = if running {
            (game.speed / 4.9).min(1.)
        } else {
            0.
        };
        self.stride = follow(self.stride, pace.sqrt(), if pace > 0. { 17. } else { 13. });
        self.air = follow(
            self.air,
            f32::from(airborne),
            if airborne { 22. } else { 38. },
        );
        self.climb = follow(self.climb, f32::from(moving && game.climbing), 24.);
        self.glide = follow(self.glide, f32::from(moving && game.glide), 18.);
        let phase = game.phase * 1.2;
        if reset || (self.grounded && airborne) {
            self.lead = if phase.sin() > 0. { -1. } else { 1. };
        }
        if !reset && !self.grounded && game.grounded && moving {
            self.landing = 0.;
            self.impact = (0.22 - 0.099 * self.velocity).clamp(0.25, 1.);
        } else {
            self.landing += delta;
        }
        let full = game.bottle.is_some();
        if !reset && full && !self.full {
            self.pickup = 0.;
        } else {
            self.pickup += delta;
        }
        self.clock = Some(time);
        self.position = position;
        self.grounded = game.grounded;
        self.velocity = game.velocity;
        self.full = full;
        let wind = self.wind.advance(game.pulse, 0.65, delta);
        let shove = self.shove.advance(game.shove, 0.35, delta);
        let dodge = self.dodge.advance(game.dash, 0.21, delta);
        let free = (1. - self.glide) * (1. - self.climb) * f32::from(!sitting);
        let dash = accent(dodge, 0.055, 0.127, 0.21) * free;
        let push = accent(shove - 0.044, 0.072, 0.134, 0.306) * free;
        let cast = accent(wind - 0.052, 0.106, 0.24, 0.598) * free;
        let take = accent(self.pickup - 0.065, 0.14, 0.22, 0.445) * free * (1. - cast);
        let listen = listen.clamp(0., 1.) * free * (1. - cast) * (1. - take);
        let reach = (take + cast + listen).clamp(0., 1.);
        let stride = self.stride * (1. - self.air) * (1. - dash);
        let land = self.impact * accent(self.landing, 0.072, 0.082, 0.315) * (1. - self.air);
        let draft = (stride + self.glide + 0.73 * dash + 0.44 * self.air).min(1.);
        self.draft = follow(self.draft, draft, 12.);
        self.trailing = follow(self.trailing, self.draft, 8.);
        Beat {
            time,
            phase,
            climb_phase: game.phase,
            swing: phase.sin() * stride,
            stride,
            acceleration: (pace.sqrt() - self.stride) * (1. - self.air) * (1. - dash),
            breath: (time * 2.72).sin() + 0.16 * (time * 5.44 - 0.9).sin(),
            sway: (time * 1.71).sin(),
            fall: ease(2.4, -5.5, game.velocity),
            land,
            dash,
            side: -game.dash_dir.dot(forward(facing).perp()),
            brace: (accent(shove, 0.052, 0.06, 0.12) + accent(wind, 0.066, 0.08, 0.17)).min(1.)
                * free,
            push,
            take,
            cast,
            boost: accent(wind, 0.105, 0.186, 0.55) * self.glide * f32::from(game.lift),
            reach,
            listen,
        }
    }
}

fn step(phase: f32) -> Vec2 {
    const TRACK: [Vec2; 8] = [
        vec2(-0.97, 0.45),
        vec2(0.07, 0.84),
        vec2(0.63, 1.31),
        vec2(0.49, 1.93),
        vec2(-0.18, 2.02),
        vec2(-1.11, 1.12),
        vec2(-1.34, -0.12),
        vec2(-0.682, -0.412),
    ];
    let frame = phase.rem_euclid(TAU) * (8. / TAU);
    let index = frame as usize;
    let fraction = frame.fract();
    let previous = TRACK[(index + 7) % 8];
    let start = TRACK[index % 8];
    let end = TRACK[(index + 1) % 8];
    let next = TRACK[(index + 2) % 8];
    let carry = (end - previous) * (1. - fraction) - (next - start) * fraction;
    start.lerp(end, ease(0., 1., fraction)) + 0.5 * carry * fraction * (1. - fraction)
}

fn sole(shin: Mat4, side: f32) -> f32 {
    let base = shin.transform_point3(vec3(side * 0.1686, 0., 0.0406));
    let row = shin.row(1);
    let radius = vec2(row.x * 0.083, row.z * 0.148).length();
    base.y - radius + (0.0105 * row.y - 0.084 * radius).min(0.)
}

fn footing(game: &Game, facing: Mat4, air: f32) -> (Mat4, f32) {
    let center = game.pos.xz();
    if !game.grounded
        || center.length_squared() >= 29.25 * 29.25
        || (land(center) - game.pos.y).abs() > 0.002
    {
        return (Mat4::IDENTITY, 0.);
    }
    let slope = |axis: Vec3| {
        let sample = facing.transform_vector3(axis).xz() * 0.25;
        let ahead = land(center + sample);
        let behind = land(center - sample);
        ((ahead - behind) * 2., 0.5 * (ahead + behind) - game.pos.y)
    };
    let (across, rise) = slope(Vec3::X);
    let (along, climb) = slope(Vec3::Z);
    let grade = vec3(across, 0., along);
    let normal = (Vec3::Y - grade * (1. - air)).normalize();
    let tilt = Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, normal));
    (tilt, rise.max(climb).max(0.))
}

impl Motion {
    fn torso(&self, beat: &Beat, sitting: bool) -> (Vec3, Vec3, Vec3) {
        let Beat {
            phase,
            swing,
            stride,
            breath,
            sway,
            fall,
            land,
            dash,
            side,
            brace,
            push,
            take,
            cast,
            listen,
            ..
        } = *beat;
        if sitting {
            return (
                vec3(-0.105 - 0.026 * breath, -0.05 + 0.055 * sway, 0.033 * sway),
                Vec3::ZERO,
                Vec3::ZERO,
            );
        }
        let weight = phase.cos() * stride;
        let idle = (1. - stride) * (1. - self.air);
        let mut chest = vec3(
            0.026 - 0.026 * breath + 0.205 * stride + 0.029 * (phase * 2.).sin() * stride,
            -0.215 * swing + 0.044 * sway * idle,
            -0.043 * weight + 0.024 * sway * idle,
        );
        let mut hips = vec3(0., 0.136 * swing, -0.047 * weight);
        let mut offset = vec3(0.024 * weight + 0.016 * sway * idle, 0., 0.026 * stride);
        chest = chest.lerp(
            vec3(0.14 - 0.22 * fall, 0.19 * self.lead, 0.095 * self.lead),
            self.air,
        );
        hips = hips.lerp(vec3(0., -0.17 * self.lead, -0.06 * self.lead), self.air);
        let pull = beat.climb_phase.sin();
        chest = chest.lerp(
            vec3(0.095 + 0.067 * pull * pull, -0.16 * pull, 0.104 * pull),
            self.climb,
        );
        hips = hips.lerp(vec3(0., 0.15 * pull, -0.095 * pull), self.climb);
        offset = offset.lerp(vec3(0.065 * pull, 0., -0.29), self.climb);
        chest = chest.lerp(vec3(0.073 + 0.033 * breath, 0., 0.057 * sway), self.glide);
        hips = hips.lerp(vec3(0., -0.06 * sway, 0.08 * breath), self.glide);
        offset = offset.lerp(vec3(0.04 * sway, 0.036 * breath, -0.07), self.glide);
        chest = chest.lerp(
            vec3(0.52 - 0.2 * side.abs(), 0.31 * side, -0.48 * side),
            dash,
        );
        offset += vec3(0.09 * side, 0., 0.046) * dash;
        chest += vec3(0.32, -0.053 * self.lead, 0.) * land;
        chest += vec3(-0.18, 0.23, 0.09) * brace + vec3(0.325, -0.11, -0.042) * push;
        chest += vec3(0.15, -0.26, -0.09) * cast + vec3(-0.043, 0.11, 0.054) * take;
        chest += vec3(-0.055, 0.087, -0.079) * listen;
        chest.x += 0.16 * beat.acceleration - 0.14 * beat.boost;
        hips.y += 0.1 * (push + cast - brace) - 0.075 * listen;
        offset.z += 0.066 * push - 0.046 * brace - 0.065 * land;
        offset.x += 0.034 * listen - 0.037 * self.bank;
        chest.z += self.bank * (0.195 + 0.19 * self.glide);
        chest.y -= 0.17 * self.bank;
        (chest, hips, offset)
    }

    fn leg(&self, beat: &Beat, side: f32, sitting: bool) -> (Vec2, f32) {
        if sitting {
            return (
                vec2(-1.53, -0.09 + side * (0.21 * beat.breath + 0.07)),
                0.04,
            );
        }
        let phase = beat.phase + if side < 0. { PI } else { 0. };
        let mut angles = step(phase) * beat.stride;
        let mut spread = -0.064 * beat.stride + 0.055 * phase.cos() * beat.stride;
        let lead = side * self.lead;
        let leap = vec2(-0.49 - lead * 0.81, 0.92 - lead * 0.71);
        let drop = vec2(-0.19 - lead * 0.26, 0.42 - lead * 0.31);
        angles = angles.lerp(leap.lerp(drop, beat.fall), self.air);
        spread += 0.093 * self.air;
        let grab = side * (beat.climb_phase - 0.28).sin();
        angles = angles.lerp(vec2(-0.96 + 0.71 * grab, -0.27 + 0.43 * grab), self.climb);
        let flutter = side * (beat.breath * 0.135 + 0.14);
        angles = angles.lerp(vec2(0.087 + flutter, 0.68 + 1.34 * flutter), self.glide);
        angles += vec2(-0.28, 0.29) * beat.boost;
        let slide = side * beat.side;
        let stagger = slide + side * (1. - beat.side.abs());
        angles = angles.lerp(
            vec2(-0.68 - 0.77 * stagger, 0.67 - 0.47 * stagger),
            beat.dash,
        );
        spread += (0.39 + 0.18 * slide) * beat.dash;
        let crouch = beat.land.max(beat.brace * 0.57).max(beat.push * 0.42);
        angles = angles.lerp(vec2(-1.37 - lead * 0.084, 0.33 + lead * 0.14), crouch);
        spread += 0.12 * crouch;
        (angles, spread)
    }
}

fn arm(bones: &mut [Mat4; 15], index: usize, shoulder: Vec3, hand: Vec3) -> Vec3 {
    let side = if index == 0 { 1. } else { -1. };
    let elbow = vec3(side * 0.258, 0.68, 0.027);
    let palm = vec3(side * 0.3175, 0.594, 0.065);
    let upper = elbow - shoulder;
    let lower = palm - elbow;
    let reach = hand - shoulder;
    let axis = reach.normalize_or_zero();
    let length = reach
        .length()
        .clamp(0.08, upper.length() + lower.length() - 0.0005);
    let along = (length * length + upper.length_squared() - lower.length_squared()) / (2. * length);
    let height = (upper.length_squared() - along * along).max(0.).sqrt();
    let pole = vec3(side, -0.88 * axis.z, -0.97);
    let bend = (pole - axis * pole.dot(axis)).normalize_or_zero();
    let joint = axis * along + bend * height;
    let lift = Quat::from_rotation_arc(upper.normalize(), joint.normalize());
    let flex = Quat::from_rotation_arc(
        lift * lower.normalize(),
        (axis * length - joint).normalize(),
    );
    let raised = around(shoulder, Mat4::from_quat(lift));
    let bent = around(shoulder + joint, Mat4::from_quat(flex)) * raised;
    bones[2 + index] = bones[12] * raised;
    bones[10 + index] = bones[12] * bent;
    bones[10 + index].transform_point3(palm)
}

impl Motion {
    fn hand(&self, beat: &Beat, side: f32, sitting: bool, lift: bool) -> Vec3 {
        if sitting {
            return vec3(side * 0.267, 0.573, -0.095 + beat.breath * 0.023);
        }
        let pump = side * (beat.phase - 0.17).sin();
        let idle = vec3(
            0.313 + 0.013 * beat.breath,
            0.592 + 0.014 * side * beat.sway,
            0.083 + 0.028 * (self.draft + side * beat.sway),
        );
        let sprint = vec3(
            0.306 - 0.064 * pump,
            0.663 + 0.166 * pump + 0.087 * pump * pump,
            0.016 + 0.226 * pump - 0.023 * pump * pump,
        );
        let mut hand = idle.lerp(sprint, beat.stride);
        let lead = side * self.lead;
        let leap = vec3(0.304 + 0.062 * lead, 0.806 - 0.119 * lead, -0.222 * lead);
        let fall = vec3(0.424, 0.911 - 0.054 * lead, 0.073 * lead);
        hand = hand.lerp(leap.lerp(fall, beat.fall), self.air);
        let pull = side * beat.climb_phase.sin();
        let climb = vec3(0.264, 0.869 + 0.185 * pull, 0.25 - 0.087 * pull.max(0.));
        hand = hand.lerp(climb, self.climb);
        hand = hand.lerp(
            vec3(0.363, 0.698, -0.186 + 0.14 * beat.side * side),
            beat.dash,
        );
        hand = hand.lerp(vec3(0.367, 0.674, -0.118), beat.land);
        hand = hand.lerp(vec3(0.314, 0.72, 0.117), beat.brace);
        hand = hand.lerp(vec3(0.19, 0.856 + 0.015 * side, 0.289), beat.push);
        if side < 0. {
            hand = hand.lerp(vec3(0.38, 0.71, -0.145), beat.cast);
            hand = hand.lerp(vec3(0.181, 0.733, 0.235), beat.listen);
        } else {
            let grip = vec3(0.254, 0.559, 0.151);
            hand = hand.lerp(grip, ease(0., 0.24, beat.reach));
            hand = hand.lerp(vec3(0.305, 0.866, 0.217), beat.take);
            hand = hand.lerp(vec3(0.344, 0.978 + 0.007 * beat.sway, 0.139), beat.listen);
            let release = if lift {
                vec3(0.341, 0.632, 0.12)
            } else {
                vec3(0.191, 0.835, 0.289)
            };
            hand = hand.lerp(release, beat.cast);
            hand += vec3(0.062, 0., 0.063) * (4. * beat.reach * (1. - beat.reach));
        }
        hand.x *= side;
        hand
    }

    fn accessories(
        &self,
        bones: &mut [Mat4; 15],
        pivots: &[Vec3; 15],
        beat: &Beat,
        palm: Vec3,
        lift: bool,
    ) {
        let time = beat.time;
        let wave = (time * 5.3).sin();
        let toss = self.draft - self.trailing;
        let scarf = vec3(
            0.113 * wave - 0.15 * beat.land + 0.41 * toss,
            0.43 * self.draft + 0.135 * beat.sway + 0.29 * self.bank,
            0.12 * beat.breath + 0.09 * beat.swing,
        );
        let tip = vec3(
            0.225 * (time * 5.3 - 1.15).sin() + 0.38 * toss,
            0.176 * (time * PI - 0.72).sin() + 0.21 * self.trailing,
            0.246 * (time * 4.47).sin() - 0.17 * beat.land,
        );
        bones[6] = bones[12] * around(pivots[6], rotate(scarf));
        bones[14] = bones[6] * around(vec3(0.246, 0.85, -0.13), rotate(tip));
        let bob = vec3(
            -0.16 * wave - 0.51 * beat.swing - 0.75 * beat.boost,
            0.,
            0.095 * beat.breath,
        );
        let tilt = vec3(if lift { 2.97 } else { 1.82 }, 0.51, -0.14) * beat.cast
            + vec3(0.015, 0., 0.245) * beat.listen
            + vec3(0.73, 0.28, -0.31) * beat.take;
        let held = ease(0., 0.31, beat.reach) * (1. - self.glide);
        let rotation = rotate(bob.lerp(tilt, held));
        let center = vec3(0.199, 0.51, 0.197);
        let clip = around(pivots[7], rotate(bob)).transform_point3(center);
        let carried = bones[13].transform_point3(clip);
        let grasp = -0.066 + 0.089 * beat.reach;
        let grip = palm + bones[12].transform_vector3(vec3(-0.028, grasp, 0.028));
        let basis = Quat::from_mat4(&bones[13]).slerp(Quat::from_mat4(&bones[12]), held);
        bones[7] = Mat4::from_translation(carried.lerp(grip, held))
            * Mat4::from_quat(basis)
            * rotation
            * Mat4::from_translation(-center);
    }

    pub fn sample(
        &mut self,
        game: &Game,
        pivots: &[Vec3; 15],
        sitting: bool,
        head: Mat4,
        listen: f32,
    ) -> Pose {
        let position = if sitting {
            vec3(-0.5, 2.34, 58.)
        } else {
            game.pos
        };
        let beat = self.advance(game, position, sitting, listen);
        let (chest, hips, mut offset) = self.torso(&beat, sitting);
        let facing = Mat4::from_rotation_y(PI - self.heading);
        let (incline, rise) = if sitting {
            (Mat4::IDENTITY, 0.)
        } else {
            footing(game, facing, self.air)
        };
        let mut bones = [Mat4::IDENTITY; 15];
        let waist = vec3(0., 0.52, 0.);
        let spine = vec3(0., 0.6, 0.);
        bones[0] = around(waist, incline.transpose() * rotate(chest * 0.3));
        let breathe = Mat4::from_translation(Vec3::Y * (0.009 * beat.breath));
        bones[12] = bones[0] * breathe * around(spine, rotate(chest * 0.7));
        bones[13] = around(waist, rotate(hips));
        let steady = vec3(-0.62 * chest.x, -0.55 * chest.y, -0.38 * chest.z);
        bones[1] = bones[12] * around(pivots[1], rotate(steady) * head);

        let bar_height = 0.782 + self.glide * 0.105;
        let bar = Mat4::from_translation(vec3(0., bar_height, 0.236))
            * Mat4::from_rotation_z(0.023 * beat.breath)
            * Mat4::from_rotation_x(-0.045 + 0.025 * beat.sway);
        let mut floor = f32::INFINITY;
        let mut palm = Vec3::ZERO;
        let balance = (1. - self.air) * (1. - beat.stride) * (1. - beat.dash);
        for (index, side) in [1., -1.].into_iter().enumerate() {
            let (angles, spread) = self.leg(&beat, side, sitting);
            let thigh = Mat4::from_rotation_z(spread * side - 2. * offset.x * balance)
                * Mat4::from_rotation_x(angles.x);
            let knee = Mat4::from_rotation_x(angles.y - angles.x);
            bones[4 + index] = bones[13] * around(pivots[4 + index], thigh);
            bones[8 + index] = bones[4 + index] * around(pivots[8 + index], knee);
            floor = floor.min(sole(bones[8 + index], side));
            let target = self.hand(&beat, side, sitting, game.lift);
            let grip = bar.transform_point3(vec3(side * 0.283, 0., 0.));
            let hand = target.lerp(
                grip,
                if game.glide && !sitting {
                    1.
                } else {
                    self.glide
                },
            );
            let contact = arm(&mut bones, index, pivots[2 + index], hand);
            if index == 0 {
                palm = contact;
            }
        }
        self.accessories(&mut bones, pivots, &beat, palm, game.lift);
        if !sitting {
            let flight = beat.stride * (0.084 * (beat.phase + 0.39).sin().powi(2) - 0.024);
            let plant =
                (-floor).max(flight - beat.land * 0.14 - beat.dash * 0.13 - beat.brace * 0.06);
            offset.y += 0.009 + rise + plant * (1. - self.air * f32::from(!game.grounded));
        }
        let model =
            Mat4::from_translation(position) * facing * incline * Mat4::from_translation(offset);
        let clearance = (1.576 - bar_height) / 0.346;
        let wing = model * bones[12] * bar * Mat4::from_scale(vec3(1., clearance, 1.));
        Pose { bones, model, wing }
    }
}
