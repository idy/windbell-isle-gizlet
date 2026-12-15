use crate::{
    game::{Game, Screen, Story},
    world::{angle_diff, bearing, KID},
};
use glam::{vec2, Mat4, Vec2, Vec3Swizzles};

#[derive(Default)]
pub struct Acting {
    last: f32,
    age: f32,
    glance: Vec2,
    turn: Vec2,
    emotion: [f32; 4],
    sequence: Option<(Screen, Story, usize)>,
    blink: f32,
    seed: u32,
    held: f32,
    idle: f32,
    tilt: f32,
    alert: f32,
}

pub struct Expression {
    pub gaze: [f32; 4],
    pub emotion: [f32; 4],
    pub contours: [[f32; 4]; 6],
    pub head: Mat4,
    pub listen: f32,
}

fn ramp(start: f32, end: f32, phase: f32) -> f32 {
    let weight = ((phase - start) / (end - start)).clamp(0., 1.);
    weight * weight * (3. - 2. * weight)
}

fn beat(start: f32, span: f32, phase: f32) -> f32 {
    let step = (phase - start) / span;
    ramp(0., 0.38, step) * (1. - ramp(0.38, 1., step))
}

impl Acting {
    pub fn sample(&mut self, game: &Game) -> Expression {
        if self.last <= 0. {
            self.blink = 1.18;
        }
        let dt = if self.last <= 0. {
            1. / 60.
        } else {
            (game.clock - self.last).clamp(0., 0.065)
        };
        self.last = game.clock;
        let response = |speed: f32| 1. - (-dt * speed).exp();
        let current = (game.screen, game.story, game.page);
        if self.sequence != Some(current) {
            self.sequence = Some(current);
            self.age = 0.;
        }
        self.age += dt;
        let age = self.age;
        let resting = game.speed < 0.18 && game.grounded && game.screen == Screen::Play;
        if resting {
            self.idle += dt;
        } else {
            self.idle = 0.;
        }
        self.blink -= dt;
        if self.blink < -0.20 {
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            self.blink = 2.35 + 2.7 * (self.seed >> 8) as f32 / 16777216.;
        }
        let closed = beat(0., 0.184, -self.blink);
        let phase = self.idle % 8.7;
        let listen_target = if game.bottle.is_some() && resting {
            ramp(0.9, 1.42, phase) * (1. - ramp(3.2, 3.86, phase))
        } else {
            0.
        };
        self.held += (listen_target - self.held) * response(13.);
        let holding = self.held;
        let action = game.pulse / 0.65;
        let turning = angle_diff(game.facing - game.yaw);
        let mut target = vec2(
            (0.15 * game.clock.sin() - 0.38 * turning.sin()).clamp(-0.7, 0.7),
            -0.04,
        );
        let mut smile = 0.48;
        let mut open = 0.;
        let mut brows = 0.04;
        let mut joy = 0.;
        let mut nod = 0.;
        let mut lean = 0.;
        let mut wide = 0.;
        let talking = game.screen == Screen::Talk;
        if talking && matches!(game.story, Story::Hello | Story::Gift | Story::Return) {
            let happy = game.story != Story::Hello;
            let shift = beat(0.42, 1.32, age);
            let response_nod = beat(1.38, 0.53, age) + 0.52 * beat(1.84, 0.48, age);
            let follow = match game.page {
                0 => 0.12 + 0.64 * shift,
                1 => 0.04 + 0.7 * beat(0.7, 2.25, age),
                _ => 0.78 * beat(0.1, 1.36, age),
            };
            target = vec2(-0.54 + 0.47 * follow, 0.14 + 0.28 * follow);
            if game.page == 2 {
                target = vec2(-0.31 + 0.37 * follow, -0.25 + 0.18 * follow);
            }
            lean = 0.16 * shift + 0.12;
            nod = response_nod * 0.14;
            if happy || game.page == 2 {
                smile = 0.97;
                open = 0.45 * response_nod + 0.11;
                joy = beat(0.5, 1.12, age);
                brows = 0.5;
            } else {
                smile = if game.page == 0 { 0.22 } else { -0.22 };
                brows = -0.44;
                open = 0.13 * shift;
                wide = 0.055 * shift;
            }
        } else if talking && game.story == Story::Hope {
            let rise = ramp(0.06, 0.55, age) - ramp(1.29, 2.85, age);
            target = vec2(-0.18 + 0.32 * rise, 0.12 - rise);
            smile = 0.92;
            open = 0.12 + 0.63 * rise;
            brows = rise;
            wide = 0.12 * rise;
            lean = -0.145 * rise;
        } else if game.screen == Screen::Finale || matches!(game.story, Story::Rung(_)) && talking {
            target = vec2(0.28 * (age * 1.1).sin(), -0.75);
            smile = 0.96;
            open = 0.24;
            brows = 0.52;
            joy = beat(1., 1.65, age);
        } else if !game.grounded || game.speed > 0.2 || action > 0. || game.shove > 0. {
            let airborne = if game.glide { 1. } else { 0. };
            smile = 0.18 + airborne * 0.57;
            open = 0.05 + 0.22 * airborne + 0.55 * action;
            brows = if game.glide { 0.26 } else { -0.68 };
            target.y = if game.glide { 0.39 } else { -0.19 };
            nod = 0.04 * (game.phase * 2.).sin();
        } else {
            let near = (KID - game.pos).xz();
            let to_child = angle_diff(bearing(near) - game.facing);
            if near.length() < 3.8 && to_child.abs() < 1.4 {
                target = vec2(-to_child * 0.7, 0.34);
            } else if phase > 2.3 {
                target.x += 0.73 * beat(2.4, 2.55, phase) - 0.6 * beat(5., 2.63, phase);
                target.y -= 0.44 * beat(2.8, 2.78, phase);
                lean = 0.07 * (phase * 1.8).cos();
            }
            if resting {
                let facing_camera = ramp(2.25, 3.03, turning.abs());
                let lift = (game.pitch + 0.16).clamp(0.12, 0.5);
                target = target.lerp(vec2(target.x * 0.45, -lift), facing_camera * 0.85);
            }
        }
        target = target.lerp(vec2(0.8, 0.47), holding);
        lean += 0.24 * holding;
        let listen_smile = beat(1.8, 1.21, phase) * holding;
        joy += listen_smile;
        smile += holding * 0.42;
        let reaction = beat(0.04, 0.4, age) * if talking { 1. } else { 0. };
        self.alert += (wide + 0.08 * reaction - self.alert) * response(12.);
        let wanted = [smile.clamp(-1., 1.), open.clamp(0., 1.), brows, joy];
        for (value, goal) in self.emotion.iter_mut().zip(wanted) {
            *value += (goal - *value) * response(14.);
        }
        self.glance = self.glance.lerp(target, response(34.));
        self.turn = self.turn.lerp(self.glance, response(6.5));
        self.tilt += (lean - self.tilt) * response(6.);
        let eye_shift = self.glance - self.turn * 0.36;
        let head = Mat4::from_rotation_y(self.turn.x * 0.44)
            * Mat4::from_rotation_z(self.tilt + 0.027 * (game.clock * 2.07).sin())
            * Mat4::from_rotation_x((self.turn.y * 0.47 + nod - 0.035).clamp(-0.52, 0.48));
        let gaze = [
            eye_shift.x,
            eye_shift.y,
            (0.93 + self.alert) * (1. - closed).min(1. - self.emotion[3]),
            closed,
        ];
        Expression {
            gaze,
            contours: morphs(gaze, self.emotion),
            emotion: self.emotion,
            head,
            listen: holding,
        }
    }
}

fn morphs(gaze: [f32; 4], emotion: [f32; 4]) -> [[f32; 4]; 6] {
    let raw = include_bytes!("../assets/models/facial.rig");
    let sample = |channel: usize, index: usize| {
        let start = (channel * 24 + index) * 4;
        f32::from_le_bytes(raw[start..start + 4].try_into().unwrap())
    };
    let [smile, open, intent, joy] = emotion;
    let shut = (1. - gaze[2]).clamp(0., 1.);
    let expression = if intent < 0. {
        (-intent, if smile < 0. { 4 } else { 3 })
    } else {
        (intent * 0.64, 5)
    };
    let brows = if intent < 0. {
        if smile < 0. {
            8
        } else {
            6
        }
    } else if joy > 0.4 {
        7
    } else {
        9
    };
    let mouth = if smile < 0. { 12 } else { 10 };
    let voice = if intent > 0.4 && smile < 0.25 {
        13
    } else if smile > 0.64 {
        11
    } else if intent < -0.5 {
        15
    } else {
        14
    };
    std::array::from_fn(|row| {
        std::array::from_fn(|col| {
            let index = row * 4 + col;
            let neutral = sample(0, index);
            let mix = |from, to, amount| from + (to - from) * amount;
            match row {
                0 | 1 => {
                    let awake = mix(neutral, sample(expression.1, index), expression.0);
                    let closed = mix(sample(1, index), sample(2, index), joy);
                    mix(awake, closed, shut)
                }
                2 => mix(neutral, sample(brows, index), intent.abs().max(joy)),
                _ => mix(
                    mix(neutral, sample(mouth, index), smile.abs()),
                    sample(voice, index),
                    open,
                ),
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eyes_lead_the_turn_and_relax_between_blinks() {
        let mut game = Game::new(Default::default(), true);
        game.begin();
        let mut acting = Acting::default();
        let mut min_open: f32 = 1.;
        let mut max_open: f32 = 0.;
        for frame in 1..=180 {
            game.clock = frame as f32 / 60.;
            let pose = acting.sample(&game);
            if frame == 3 {
                assert!(pose.gaze[0] < -0.35);
                assert!(acting.turn.x.abs() < acting.glance.x.abs() * 0.4);
            }
            min_open = min_open.min(pose.gaze[2]);
            max_open = max_open.max(pose.gaze[2]);
            assert!(pose.head.is_finite());
        }
        assert!(min_open < 0.04 && max_open > 0.9);
    }

    #[test]
    fn resting_courier_looks_up_only_when_facing_the_camera() {
        let mut game = Game::new(Default::default(), true);
        game.screen = Screen::Play;
        game.pitch = 0.31;
        let mut acting = Acting::default();
        game.facing = game.yaw + std::f32::consts::PI;
        for frame in 1..=60 {
            game.clock = frame as f32 / 60.;
            acting.sample(&game);
        }
        assert!(acting.turn.y < -0.25);
        game.yaw = game.facing;
        for frame in 61..=120 {
            game.clock = frame as f32 / 60.;
            acting.sample(&game);
        }
        assert!(acting.turn.y > -0.1);
    }

    #[test]
    fn listening_fades_in_and_out() {
        let mut game = Game::new(Default::default(), true);
        game.screen = Screen::Play;
        game.bottle = Some(0);
        let mut acting = Acting::default();
        let mut last = 0.;
        for frame in 1..=270 {
            game.clock = frame as f32 / 60.;
            let pose = acting.sample(&game);
            assert!((pose.listen - last).abs() < 0.065);
            if frame == 130 {
                assert!(pose.listen > 0.98);
            }
            last = pose.listen;
        }
        assert!(last < 0.01);
    }
}
