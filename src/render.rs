use crate::mesh::ring;
use crate::{
    game::{Game, Screen, Story},
    gpu::{Batch, Model},
    mesh::Shape,
    props,
    scenery::*,
    world::*,
};
use glam::{vec3, Mat4, Vec3, Vec3Swizzles};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

struct Part {
    gpu: Model,
    tris: usize,
    joints: [Vec3; 15],
}
impl From<Shape> for Part {
    fn from(shape: Shape) -> Self {
        Self {
            gpu: Model::new(&shape),
            tris: shape.indices.len() / 3,
            joints: shape.joints,
        }
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    pub tris: usize,
    pub calls: usize,
    pub vertices: usize,
}
struct Frame<'a> {
    batch: &'a mut Batch,
    stats: Stats,
    eye: Vec3,
    direction: Vec3,
}
impl Frame<'_> {
    fn visible(&self, at: Vec3, radius: f32) -> bool {
        let offset = at - self.eye;
        self.direction.dot(offset) > offset.length() * 0.63 - radius * 1.5
    }
    fn send(&mut self, part: &Part, transforms: &[Mat4], bones: Option<&[Mat4; 15]>, mode: i32) {
        if transforms.is_empty() {
            return;
        }
        self.batch.draw(&part.gpu, transforms, bones, mode);
        self.stats.tris += part.tris * transforms.len();
        self.stats.calls += self.batch.calls(transforms.len());
    }
    fn fixed(&mut self, part: &Part, mode: i32) {
        self.at(part, Mat4::IDENTITY, mode)
    }
    fn at(&mut self, part: &Part, transform: Mat4, mode: i32) {
        self.send(part, &[transform], None, mode)
    }
    fn decorate(&mut self, part: &Part, poses: &[Mat4], mode: i32) {
        let mut room = (17200usize.saturating_sub(self.stats.tris) / part.tris).min(poses.len());
        while room > 0 && self.stats.calls + self.batch.calls(room) > 29 {
            room -= 1;
        }
        self.send(part, &poses[..room], None, mode)
    }
}

pub struct View {
    batch: Batch,
    sky: Part,
    sea: Part,
    reefs: Part,
    land: Part,
    paths: Part,
    waterfall: Part,
    districts: [[Part; 2]; 5],
    board: Part,
    rotor: Part,
    wheel: Part,
    bell: Part,
    sail: Part,
    whale: Part,
    crab: Part,
    traveler: Part,
    child: Part,
    wing: Part,
    shadow: Part,
    shard: Part,
    tree: Part,
    far: Part,
    grass: [Part; 2],
    trees: Vec<Vec3>,
    poles: Part,
    gold: Part,
    white: Part,
    wind: Part,
    step: Part,
    ledge: Part,
    flags: Part,
    instances: Vec<Mat4>,
    tufts: Vec<(Vec3, Mat4)>,
    rope: Part,
    proxies: Vec<Mat4>,
}
pub fn camera(game: &Game) -> (Vec3, Vec3) {
    if game.screen == Screen::Finale && game.page == 0 {
        return (vec3(6., 31., 54.), vec3(2., 11., -4.));
    }
    if game.screen == Screen::Finale && game.page > 0 {
        return (vec3(2.88, 2.84, 63.4), vec3(0., 4.22, 51.4));
    }
    if game.screen == Screen::Talk
        && matches!(game.story, Story::Hello | Story::Gift | Story::Return)
    {
        return (vec3(-1.1, 4.73, 51.4), vec3(0.87, 3.68, 54.6));
    }
    let dir = forward(game.yaw);
    let gaze = vec3(dir.x, 0., dir.y);
    let distance = if game.glide { 6.45 } else { 4.5 };
    let pitch = game.pitch;
    let start = game.pos + Vec3::Y * 1.18;
    let focus = start + gaze * 1.55 + Vec3::Y * if game.glide { 0.85 } else { 0.18 };
    let mut eye =
        start - gaze * (distance * pitch.cos()) + Vec3::Y * (0.74 + distance * pitch.sin());
    for index in 1..=16 {
        let amount = index as f32 / 16.;
        let point = start.lerp(eye, amount);
        if blocked(point.xz(), point.y) || game.surface(point.xz()) > point.y - 0.22 {
            eye = start.lerp(eye, (amount - 0.08).max(0.22));
            eye.y += 0.3;
            break;
        }
    }
    (eye, focus)
}

fn around(joint: Vec3, transform: Mat4) -> Mat4 {
    Mat4::from_translation(joint) * transform * Mat4::from_translation(-joint)
}
fn person(part: &Part, game: &Game, kid: bool, sitting: bool) -> [Mat4; 15] {
    let mut bones = [Mat4::IDENTITY; 15];
    let pivots = part.joints;
    let time = game.clock;
    let sway = (time * 2.8).sin();
    let stride = if kid || !game.grounded || game.screen != Screen::Play {
        0.
    } else {
        (game.speed / 4.9).min(1.)
    };
    let run = game.phase.sin() * stride;
    let listen =
        !kid && game.bottle.is_some() && game.speed < 0.01 && game.grounded && time % 9. > 6.4;
    let arms = if sitting {
        [if kid { -1.13 } else { 0.1 }, 0.08]
    } else if kid {
        [-0.17 - 0.14 * sway, 0.09]
    } else if game.climbing {
        [
            -2.5 + 0.55 * game.phase.sin(),
            -2.5 - 0.55 * game.phase.sin(),
        ]
    } else if game.glide {
        [-2.862, -2.862]
    } else if game.shove > 0. || game.pulse > 0. {
        [-1.5, -1.56]
    } else if listen {
        [-0.15, -2.07]
    } else if !game.grounded {
        [-1.24, 0.55]
    } else {
        [0.84 * run, -0.84 * run]
    };
    let head = if listen {
        Mat4::from_rotation_z(0.26) * Mat4::from_rotation_y(-0.52)
    } else {
        Mat4::from_rotation_x(if sitting || game.sail_time > 0. {
            -0.28
        } else {
            -0.08 * stride
        }) * Mat4::from_rotation_y(0.12 * sway * (1. - stride))
    };
    bones[1] = around(pivots[1], head);
    for side in 0..2 {
        let sign = 1. - side as f32 * 2.;
        let swing = run * sign;
        let hip = if sitting {
            -1.57
        } else if game.climbing {
            -0.65 + sign * game.phase.sin() * 0.48
        } else if !game.grounded {
            0.15 + 0.16 * sign
        } else {
            -0.25 * stride - 0.86 * swing
        };
        let knee = if sitting {
            1.55 + 0.2 * sway * sign
        } else if game.climbing {
            1.2
        } else if !game.grounded {
            0.55
        } else {
            (0.25 + 0.83 * (-game.phase.cos() * sign).max(0.)) * stride
        };
        bones[side + 2] = around(pivots[side + 2], Mat4::from_rotation_x(arms[side]));
        bones[side + 4] = around(pivots[side + 4], Mat4::from_rotation_x(hip));
        bones[side + 8] = bones[side + 4] * around(pivots[side + 8], Mat4::from_rotation_x(knee));
    }
    bones[6] = around(
        pivots[6],
        Mat4::from_rotation_x(0.13 * (time * 5.2).sin() + 0.15 * stride)
            * Mat4::from_rotation_y(0.16 * sway),
    );
    bones[7] = if listen {
        Mat4::from_translation(vec3(-0.253, 1.34, 0.254) - pivots[7])
    } else if game.pulse > 0. {
        Mat4::from_translation(vec3(-0.25, 1.02, 0.61) - pivots[7])
    } else {
        around(pivots[7], Mat4::from_rotation_x(0.15 * sway))
    };
    let eyes = if time % 4. < 0.115 || game.screen == Screen::Finale {
        11
    } else {
        10
    };
    let mouth = if listen {
        14
    } else if sitting || game.sail_time > 0. {
        13
    } else {
        12
    };
    for index in 10..15 {
        bones[index] = if index == eyes || index == mouth {
            bones[1]
        } else {
            Mat4::from_scale(Vec3::ZERO)
        };
    }
    bones
}
impl View {
    pub fn new(game: &Game) -> Self {
        let trees = flora();
        let tufts = (0..1800)
            .filter_map(|index| {
                let point = ring(seed(index + 309) * TAU).xz() * (seed(index + 137).sqrt() * 43.);
                let spot = vec3(point.x, land(point), point.y);
                (path_dist(point) >= 1.65 && !blocked(point, 2.))
                    .then(|| (spot, pose(spot, index as f32, 0.78 + seed(index) * 0.45)))
            })
            .collect();
        let mut poles = Shape::default();
        for wheel in WHEELS {
            poles.frustum(wheel, 1.78, 0.102, 0.08, 5, 0x975b34);
            poles.frustum(wheel + Vec3::Y * 1.06, 0.23, 0.115, 0.115, 5, 0x1e90e8);
            poles.tri(
                wheel + Vec3::Y * 1.26,
                wheel + Vec3::Y * 0.93,
                wheel + vec3(0.93, 1.16, 0.26),
                0x2086ef,
            );
        }
        let mut shadow = Shape::default();
        shadow.gem(Vec3::ZERO, vec3(0.48, 0.007, 0.34), 10, 0x765862);
        let mut shard = Shape::default();
        shard.gem(Vec3::ZERO, vec3(0.24, 0.58, 0.24), 6, 0xffbf2c);
        shard.gem(Vec3::ZERO, vec3(0.36, 0.12, 0.36), 6, 0xfffbbc);
        let mut step = Shape::default();
        step.frustum(Vec3::NEG_Y, 1., 0.56, 0.5, 7, 0xb2a795);
        step.frustum(Vec3::NEG_Y * 0.08, 0.056, 0.55, 0.55, 7, 0xfffef3);
        let mut ledge = Shape::default();
        ledge.block(Vec3::NEG_Y * 0.14, vec3(20., 0.28, 1.8), 0xb87334);
        let mut flags = Shape::default();
        for at in [vec3(-15.6, 9.2, -66.4), vec3(-11.7, 9.2, -67.)] {
            flags.beam(at, at + Vec3::Y * 4., 0.09, 0x804627);
            for index in 0..10 {
                let ribbon = |num: usize| {
                    at + vec3(
                        (num as f32 * 0.81).sin() * 0.51,
                        3.96 - num as f32 * 0.114,
                        num as f32 * 0.57,
                    )
                };
                let now = ribbon(index);
                let next = ribbon(index + 1);
                flags.quad(
                    now,
                    next,
                    next - Vec3::Y * 0.4,
                    now - Vec3::Y * 0.4,
                    0xfa4023,
                );
            }
        }
        let rod = |color| {
            let mut geo = Shape::default();
            geo.block(Vec3::ZERO, Vec3::ONE, color);
            Part::from(geo)
        };
        Self {
            batch: Batch::new(),
            sky: sky().into(),
            sea: sea().into(),
            reefs: reefs().into(),
            land: terrain().into(),
            paths: routes().into(),
            waterfall: falls().into(),
            districts: std::array::from_fn(|zone| {
                [
                    district(game, zone, false).into(),
                    district(game, zone, true).into(),
                ]
            }),
            board: board().into(),
            rotor: props::rotor().into(),
            wheel: props::wheel().into(),
            bell: props::bell().into(),
            sail: props::sail().into(),
            whale: props::whale().into(),
            crab: props::crab().into(),
            traveler: Shape::model("traveler").into(),
            child: Shape::model("child").into(),
            wing: Shape::model("wing").into(),
            shadow: shadow.into(),
            shard: shard.into(),
            tree: props::tree().into(),
            far: far_tree().into(),
            proxies: Vec::with_capacity(128),
            grass: [meadow(false).into(), meadow(true).into()],
            trees,
            poles: poles.into(),
            gold: rod(0xf9b84a),
            white: rod(0xeaffff),
            wind: windstrip().into(),
            step: step.into(),
            ledge: ledge.into(),
            flags: flags.into(),
            instances: Vec::with_capacity(64),
            tufts,
            rope: ladder(game).into(),
        }
    }
    pub fn draw(&mut self, game: &Game) -> Stats {
        let (eye, target) = camera(game);
        let direction = (target - eye).normalize();
        let projection = Mat4::perspective_rh(53_f32.to_radians(), 4. / 3., 0.08, 320.);
        let camera = Mat4::look_at_rh(eye, target, Vec3::Y);
        let time = game.time;
        self.batch
            .begin(projection * camera, eye, time, game.sunset);
        let mut frame = Frame {
            batch: &mut self.batch,
            stats: Stats::default(),
            eye,
            direction,
        };
        let note = if game.screen == Screen::Finale {
            game.save.order.get((game.reprise / 0.49) as usize).copied()
        } else {
            None
        };
        let poses = &mut self.instances;
        let sitting = game.screen == Screen::Finale && game.page > 0;
        let stride = if game.grounded && game.screen == Screen::Play {
            game.speed.min(5.) * 0.016
        } else {
            0.
        };
        let hero = if sitting {
            vec3(-0.5, 2.34, 58.)
        } else {
            game.pos + Vec3::Y * (stride * game.phase.sin().abs() + 0.012)
        };
        let rotation = if sitting { PI } else { PI - game.facing };
        let pose_hero = pose(hero, rotation, 1.);
        frame.send(
            &self.traveler,
            &[pose_hero],
            Some(&person(&self.traveler, game, false, sitting)),
            6,
        );
        if game.glide && !sitting {
            frame.at(
                &self.wing,
                pose_hero
                    * Mat4::from_translation(vec3(0., 1.51, 0.16))
                    * Mat4::from_rotation_z(0.045 * (time * 2.2).sin()),
                6,
            );
        }
        let distance = eye.distance(KID);
        if distance < 23. && frame.visible(KID, 3.) {
            let child = if sitting { vec3(0.76, 2.43, 58.) } else { KID };
            let angle = if sitting {
                PI
            } else {
                PI - bearing((hero - child).xz())
            };
            frame.send(
                &self.child,
                &[pose(child, angle, 1.)],
                Some(&person(&self.child, game, true, sitting)),
                6,
            );
        }
        if !sitting {
            let floor = game.surface(hero.xz());
            poses.clear();
            if floor > 0. && !game.climbing {
                poses.push(pose(vec3(hero.x, floor + 0.115, hero.z), 0., 1.));
            }
            if distance < 23. {
                poses.push(pose(KID + Vec3::Y * 0.042, 0., 0.87));
            }
            for wheel in WHEELS {
                if wheel.distance(eye) < 20. {
                    poses.push(pose(wheel + Vec3::Y * 0.044, 0., 0.65));
                }
            }
            if eye.distance(BELLS[2]) < 34. {
                for index in 0..3 {
                    poses.push(pose(crab(index, time) + Vec3::Y * 0.04, 0., 1.4));
                }
            }
            frame.send(&self.shadow, poses, None, 0);
        }
        frame.fixed(&self.land, 7);
        frame.fixed(&self.paths, 0);
        let centers = [vec3(0., 4., 43.), MILL, BELLS[1], vec3(55., 3., 8.), SPIRE];
        for (zone, center) in centers.iter().enumerate() {
            if !frame.visible(*center, [20., 19., 27., 18., 22.][zone]) {
                continue;
            }
            let detail = usize::from(center.distance(eye) < [31., 32., 38., 27., 34.][zone]);
            frame.fixed(&self.districts[zone][detail], 0)
        }
        if frame.visible(MILL, 13.) {
            frame.at(
                &self.rotor,
                pose(MILL + vec3(3.39, 6.2, 0.), FRAC_PI_2, 1.) * Mat4::from_rotation_z(game.swing),
                0,
            );
            if eye.distance(MILL) < 33. {
                let shake = if game.still > 0. {
                    0.038 * (time * 30.).sin()
                } else {
                    0.
                };
                frame.at(
                    &self.board,
                    pose(vec3(-50., 3., 0.), 0., 1.)
                        * Mat4::from_rotation_x(game.bridge_angle() + shake),
                    0,
                );
                if game.save.kite == 0 {
                    frame.at(&self.whale, pose(SMALL + Vec3::Y * 0.54, 0., 0.53), 0);
                }
            }
        }
        if frame.visible(BELLS[1], 25.) {
            frame.fixed(&self.waterfall, 3);
            if eye.distance(BELLS[1]) < 35. {
                frame.fixed(&self.flags, 1);
            }
        }
        if game.rung(1) && frame.visible(vec3(-10., 3., -52.), 16.) {
            frame.fixed(&self.rope, 0);
        }
        if eye.distance(BELLS[2]) < 34. {
            poses.clear();
            for (index, flip) in game.flip.iter().enumerate() {
                let spot = crab(index, time);
                let mut transform = pose(spot, -FRAC_PI_2, 1.);
                if *flip > 0. {
                    transform = pose(spot + Vec3::Y * 0.7, -FRAC_PI_2, 1.)
                        * Mat4::from_rotation_z(PI + 0.12 * (time * 20.).sin());
                }
                poses.push(transform);
            }
            frame.send(&self.crab, poses, None, 0);
            poses.clear();
            for tile in &game.tiles {
                if tile.kind == Tile::Reef {
                    poses.push(stretch(tile.at, vec3(3., 2., 3.)));
                }
                if tile.kind == Tile::Shortcut && game.rung(2) {
                    frame.at(&self.ledge, pose(tile.at, 0., 1.), 0);
                }
            }
            frame.send(&self.step, poses, None, 0);
        }
        frame.fixed(&self.poles, 0);
        poses.clear();
        for (index, point) in WHEELS.iter().enumerate() {
            if !frame.visible(*point, 3.) || point.distance(eye) > 42. {
                continue;
            }
            let angle = if matches!(index, 1 | 2) {
                FRAC_PI_2
            } else if index == 4 {
                -FRAC_PI_2
            } else {
                0.
            };
            let offset = Mat4::from_rotation_y(angle).transform_vector3(vec3(0., 1.76, 0.13));
            let phase = if game.bottle == Some(index) {
                0.
            } else if index == 1 {
                game.swing
            } else {
                time * 2.4
            };
            poses.push(pose(*point + offset, angle, 1.) * Mat4::from_rotation_z(phase));
        }
        frame.send(&self.wheel, poses, None, 0);
        poses.clear();
        for (index, point) in BELLS.iter().enumerate() {
            if !frame.visible(*point, 6.) {
                continue;
            }
            let sway = if note == Some(index) {
                0.66 * (game.clock * 12.).sin()
            } else if game.rung(index) {
                0.29 * (game.clock * 3.).sin()
            } else {
                0.
            };
            poses.push(pose(*point + Vec3::Y * 3.9, 0., 1.) * Mat4::from_rotation_z(sway));
        }
        poses.push(
            pose(SPIRE + vec3(0., 8.3, -1.6), 0., 3.45)
                * Mat4::from_rotation_z(game.sunset * 0.33 * (game.clock * 3.).sin()),
        );
        frame.send(&self.bell, poses, None, 0);
        frame.send(
            &self.sail,
            &[
                pose(
                    SAILS[0],
                    FRAC_PI_2,
                    if game.save.bridge { 0.55 } else { 1. },
                ),
                pose(SAILS[1], 0., 1.),
            ],
            None,
            0,
        );
        poses.clear();
        for (index, point) in SHARDS.iter().enumerate() {
            if game.save.shards & (1 << index) == 0
                && frame.visible(*point, 2.)
                && point.distance(eye) < 34.
            {
                poses.push(pose(
                    *point + Vec3::Y * (1. + 0.19 * (time * 3.).sin()),
                    time * 1.7,
                    1.,
                ));
            }
        }
        frame.send(&self.shard, poses, None, 5);
        if distance < 32. {
            let offset = if sitting {
                vec3(3.7, 6.2 + 0.4 * game.clock.sin(), -8.)
            } else {
                vec3(0., 0.5 + 2.6 * (game.sail_time * PI / 3.).sin(), 0.)
            };
            let kite = KITE + offset;
            frame.at(
                &self.whale,
                pose(kite, 0.23, if sitting { 1.65 } else { 0.91 }),
                6,
            );
            frame.at(
                &self.white,
                line(
                    if sitting {
                        vec3(0.76, 3.37, 58.)
                    } else {
                        KID + Vec3::Y * 0.65
                    },
                    kite,
                    0.021,
                ),
                5,
            );
        }
        poses.clear();
        for (index, bell) in BELLS.iter().enumerate() {
            let from = *bell + Vec3::Y * 4.;
            let end = SAFE[6] + Vec3::Y * 1.8;
            let slack = match index {
                0 => Vec3::Z * 8.,
                1 => Vec3::NEG_X * 14.,
                _ => Vec3::NEG_Z * 12.,
            };
            let high = from.lerp(end, 0.5) - Vec3::Y * 4. + slack;
            for step in 0..6 {
                let arc = |portion: f32| {
                    if game.rung(index) {
                        sky_line(index, portion) + Vec3::Y * 1.8
                    } else {
                        from.lerp(high, portion)
                            .lerp(high.lerp(end, portion), portion)
                    }
                };
                poses.push(line(
                    arc(step as f32 / 6.),
                    arc((step + 1) as f32 / 6.),
                    if game.rung(index) { 0.083 } else { 0.034 },
                ));
            }
        }
        frame.send(&self.gold, poses, None, 0);
        if let Some(active) = note {
            let parts = &mut poses[active * 6..active * 6 + 6];
            for transform in parts.iter_mut() {
                *transform *= Mat4::from_scale(vec3(6., 1., 6.));
            }
            frame.send(&self.white, parts, None, 5);
        }
        poses.clear();
        if eye.distance(MILL) < 30.
            && !game.save.bridge
            && !(game.bottle == Some(1) && game.aligned())
        {
            for index in 0..4 {
                poses.push(pose(
                    vec3(-50., 2.65 + ((index as f32 + time * 3.) % 4.) * 0.6, 0.),
                    -time * 3.,
                    2.2,
                ));
            }
        }
        if game.all() {
            for index in 0..7 {
                let offset = index as f32;
                poses.push(pose(
                    VENT + Vec3::Y * ((time * 3. + offset * 2.7) % 18.),
                    offset + time * 1.4,
                    2.,
                ));
            }
        }
        if game.pulse > 0. {
            for index in 0..4 {
                let phase = (0.65 - game.pulse) * 1.52;
                let mut spot = game.pos + Vec3::Y * 0.65;
                if !game.lift {
                    spot += vec3(game.wind_dir.x, 0., game.wind_dir.y) * phase * 7.;
                }
                let spin = if game.lift {
                    Mat4::IDENTITY
                } else {
                    Mat4::from_rotation_x(FRAC_PI_2)
                };
                poses.push(
                    pose(
                        spot + Vec3::Y * (index as f32 * 0.2),
                        time * 4.,
                        0.3 + phase * 1.18,
                    ) * spin,
                );
            }
        }
        frame.send(&self.wind, poses, None, 5);
        frame.at(&self.sea, Mat4::from_translation(Vec3::Y * game.tide()), 2);
        frame.at(&self.sky, Mat4::from_translation(eye), 4);
        poses.clear();
        self.proxies.clear();
        for (index, point) in self.trees.iter().enumerate() {
            if !frame.visible(*point, 4.) || between(eye.xz(), hero.xz(), point.xz()) <= 1.9 {
                continue;
            }
            let transform = pose(*point, index as f32, 0.76 + seed(index) * 0.49);
            if poses.len() < 16 && point.distance_squared(eye) < 640. {
                poses.push(transform);
            } else {
                self.proxies.push(transform);
            }
        }
        frame.decorate(&self.reefs, &[Mat4::IDENTITY], 0);
        frame.decorate(&self.tree, poses, 1);
        frame.decorate(&self.far, &self.proxies, 1);
        for (level, grass) in self.grass.iter().enumerate() {
            poses.clear();
            for &(spot, transform) in &self.tufts {
                let offset = spot.xz().distance_squared(eye.xz());
                if (level == 0 && offset > 144.)
                    || (level == 1 && !(144.0..1024.).contains(&offset))
                {
                    continue;
                }
                if !frame.visible(spot, 1.2) {
                    continue;
                }
                poses.push(transform);
                if poses.len() == 32 {
                    break;
                }
            }
            frame.decorate(grass, poses, 1);
        }
        frame.batch.end();
        frame.stats
    }
}
