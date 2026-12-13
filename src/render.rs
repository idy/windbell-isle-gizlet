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
    allowance: usize,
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
        let mut room =
            (self.allowance.saturating_sub(self.stats.tris) / part.tris).min(poses.len());
        while room > 0 && self.stats.calls + self.batch.calls(room) > 29 {
            room -= 1;
        }
        self.send(part, &poses[..room], None, mode)
    }
}

pub struct View {
    batch: Batch,
    camera: Follow,
    motion: crate::motion::Motion,
    acting: crate::expression::Acting,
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
    skipper: Part,
    wing: Part,
    shadow: Part,
    shard: Part,
    leaves: Part,
    grass: [Part; 2],
    trees: Vec<crate::landscape::Plant>,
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
}
#[derive(Default)]
struct Follow {
    last: f32,
    center: Vec3,
    reach: f32,
    opening: f32,
}
impl Follow {
    fn camera(&mut self, game: &Game) -> (Vec3, Vec3) {
        let gap = game.clock - self.last;
        let reset = self.last == 0.
            || self.center.distance_squared(game.pos) > 9.
            || !(0.0..=0.25).contains(&gap);
        let weight = |speed: f32| if reset { 1. } else { 1. - (-gap * speed).exp() };
        self.last = game.clock;
        let height = self.center.y
            + (game.pos.y - self.center.y) * weight(if game.grounded { 23. } else { 13. });
        self.center = game.pos.with_y(height);
        self.opening += ((if game.glide { 1. } else { 0. }) - self.opening) * weight(8.);
        if game.screen == Screen::Finale && game.page == 0 {
            return (vec3(6., 31., 54.), vec3(2., 11., -4.));
        }
        if game.screen == Screen::Finale && game.page == 1 {
            return (vec3(1.32, 4.3, 56.22), vec3(0.8, 3.94, 53.67));
        }
        if game.screen == Screen::Finale && game.page > 0 {
            return (vec3(2.88, 2.84, 63.4), vec3(0., 4.22, 51.4));
        }
        if game.screen == Screen::Talk
            && matches!(game.story, Story::Hello | Story::Gift | Story::Return)
        {
            if game.story == Story::Hello && game.page == 2 {
                return (vec3(0.44, 4.105, 53.55), vec3(0., 4.026, 55.));
            }
            if game.story == Story::Hello && game.page == 1 {
                return (vec3(0.64, 4.13, 52.84), vec3(1.65, 3.82, 54.));
            }
            return (vec3(0.16, 4.17, 52.02), vec3(0.99, 3.77, 54.65));
        }
        let dir = forward(game.yaw);
        let gaze = vec3(dir.x, 0., dir.y);
        let distance = 3.86 + 2.59 * self.opening;
        let pitch = game.pitch;
        let start = self.center + Vec3::Y * 1.18;
        let focus = start + gaze * 1.55 + Vec3::Y * (0.18 + 0.67 * self.opening);
        let eye =
            start - gaze * (distance * pitch.cos()) + Vec3::Y * (0.74 + distance * pitch.sin());
        let mut reach = 1.0;
        for index in 1..=16 {
            let amount = index as f32 / 16.;
            let point = start.lerp(eye, amount);
            if blocked(point.xz(), point.y) || game.surface(point.xz()) > point.y - 0.22 {
                reach = (amount - 0.08).max(0.22);
                break;
            }
        }
        self.reach = (self.reach + (reach - self.reach) * weight(8.)).min(reach);
        (
            start.lerp(eye, self.reach) + Vec3::Y * ((1. - self.reach) * 0.41),
            focus,
        )
    }
}

fn around(joint: Vec3, transform: Mat4) -> Mat4 {
    Mat4::from_translation(joint) * transform * Mat4::from_translation(-joint)
}
fn child_pose(part: &Part, game: &Game, sitting: bool) -> [Mat4; 15] {
    let mut bones = [Mat4::IDENTITY; 15];
    let pivots = part.joints;
    let time = game.clock;
    let talk = game.screen == Screen::Talk;
    let excited = game.sail_time > 0. || game.save.kite == 2;
    let gaze = if sitting || excited { -0.36 } else { -0.09 };
    let nod = if talk {
        0.073 * (time * 5.6).sin()
    } else {
        0.035 * (time * 2.4).sin()
    };
    let twist = Mat4::from_rotation_y(0.1 * (time * 1.8).sin());
    bones[1] = around(
        pivots[1],
        twist
            * Mat4::from_rotation_x(gaze + nod)
            * Mat4::from_rotation_z(0.085 * (time * 2.1).cos()),
    );
    for side in 0..2 {
        let sign = 1. - 2. * side as f32;
        let wave = if talk && side == 0 {
            -1.2 - 0.55 * (time * 4.).sin()
        } else {
            -0.13 + sign * 0.09 * (time * 2.6).sin()
        };
        bones[side + 2] = around(
            pivots[side + 2],
            Mat4::from_rotation_x(if sitting && side == 0 { -1.18 } else { wave }),
        );
        if sitting {
            bones[side + 4] = around(pivots[side + 4], Mat4::from_rotation_x(-1.51));
            bones[side + 8] = bones[side + 4]
                * around(
                    pivots[side + 8],
                    Mat4::from_rotation_x(1.54 + sign * 0.4 * (time * 3.8).cos()),
                );
        }
    }
    let eyes = if time % 3.3 < 0.14 || sitting { 11 } else { 10 };
    let mouth = if talk && (time * 12.).sin() > 0.3 {
        13
    } else if excited || talk {
        12
    } else {
        14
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
    pub fn new(game: &Game, lite: bool) -> Self {
        let trees = crate::landscape::grove();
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
        shadow.quad(
            vec3(-1., 0., -1.),
            vec3(-1., 0., 1.),
            vec3(1., 0., 1.),
            vec3(1., 0., -1.),
            0xffffff,
        );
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
        let mut light = crate::sun::LightMap::new();
        light.add(&poles);
        light.foliage(&trees);
        let districts = std::array::from_fn(|zone| {
            let near = district(game, zone, true);
            light.add(&near);
            [district(game, zone, false).into(), near.into()]
        });
        Self {
            batch: Batch::new(light),
            camera: Default::default(),
            motion: Default::default(),
            acting: Default::default(),
            sky: crate::landscape::horizon().into(),
            sea: sea().into(),
            reefs: reefs().into(),
            land: terrain().into(),
            paths: routes().into(),
            waterfall: falls().into(),
            districts,
            board: board().into(),
            rotor: props::rotor().into(),
            wheel: props::wheel().into(),
            bell: props::bell().into(),
            sail: props::sail().into(),
            whale: props::whale().into(),
            crab: props::crab().into(),
            traveler: Shape::courier(lite).into(),
            child: Shape::actor("minnow", lite).into(),
            skipper: Shape::actor("skipper", lite).into(),
            wing: Shape::model("wing").into(),
            shadow: shadow.into(),
            shard: shard.into(),
            leaves: crate::landscape::leaf_card().into(),
            grass: [meadow(false).into(), meadow(true).into()],
            trees,
            poles: poles.into(),
            gold: rod(0xf9b84a),
            white: rod(0xeaffff),
            wind: windstrip().into(),
            step: step.into(),
            ledge: ledge.into(),
            flags: flags.into(),
            instances: Vec::with_capacity(160),
            tufts,
            rope: ladder(game).into(),
        }
    }
    #[cfg(not(target_os = "emscripten"))]
    pub fn settle(&mut self, game: &mut Game) {
        self.camera = Default::default();
        self.motion = Default::default();
        self.acting = Default::default();
        let clock = game.clock;
        for step in 0..36 {
            game.clock = clock - (36 - step) as f32 / 60.;
            let face = self.acting.sample(game);
            self.motion.sample(
                game,
                &self.traveler.joints,
                game.screen == Screen::Finale && game.page > 0,
                face.head,
                face.listen,
            );
        }
        game.clock = clock;
    }
    pub fn draw(&mut self, game: &Game) -> Stats {
        let (eye, target) = self.camera.camera(game);
        let direction = (target - eye).normalize();
        let projection = Mat4::perspective_rh(53_f32.to_radians(), 4. / 3., 0.08, 320.);
        let camera = Mat4::look_at_rh(eye, target, Vec3::Y);
        let time = game.time;
        self.batch
            .begin(projection * camera, eye, game.clock, game.sunset);
        let face = self.acting.sample(game);
        self.batch.expression(&face);
        let mut frame = Frame {
            batch: &mut self.batch,
            allowance: 17200
                + self.traveler.tris.saturating_sub(2000)
                + self.child.tris.saturating_sub(1200),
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
        let reunion = game.screen == Screen::Finale && game.page == 1;
        let sitting = game.screen == Screen::Finale && game.page > 1;
        let courier =
            self.motion
                .sample(game, &self.traveler.joints, sitting, face.head, face.listen);
        let hero = courier.model.transform_point3(Vec3::ZERO);
        if !reunion {
            frame.send(&self.traveler, &[courier.model], Some(&courier.bones), 11);
        } else {
            let mut bones = [Mat4::IDENTITY; 15];
            let pivots = self.skipper.joints;
            let beat = (game.clock * 2.).sin();
            bones[1] = around(
                pivots[1],
                Mat4::from_rotation_x(0.24 + 0.064 * beat)
                    * Mat4::from_rotation_y(0.06 + beat * 0.18)
                    * Mat4::from_rotation_z(0.118),
            );
            bones[2] = around(pivots[2], Mat4::from_rotation_x(-0.12 + beat * 0.05));
            bones[3] = around(
                pivots[3],
                Mat4::from_rotation_x(-0.78) * Mat4::from_rotation_z(-0.28),
            );
            frame.send(
                &self.skipper,
                &[pose(vec3(1.12, 3., 53.63), -0.218, 1.)],
                Some(&bones),
                13,
            );
        }
        if game.glide && !sitting {
            frame.at(&self.wing, courier.wing, 6);
        }
        let distance = eye.distance(KID);
        if distance < 23. && frame.visible(KID, 3.) {
            let child = if sitting {
                vec3(0.76, 2.56, 58.)
            } else if reunion {
                vec3(0.39, 3., 53.99)
            } else {
                KID
            };
            let angle = if reunion {
                0.52
            } else if game.screen == Screen::Talk && game.story == Story::Hello {
                PI + 0.88
            } else if sitting {
                PI
            } else {
                PI - bearing((hero - child).xz())
            };
            frame.send(
                &self.child,
                &[pose(child, angle, 1.)],
                Some(&child_pose(&self.child, game, sitting)),
                12,
            );
        }
        frame.fixed(&self.land, 7);
        frame.fixed(&self.paths, 10);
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
            for flipped in [false, true] {
                poses.clear();
                for (index, flip) in game.flip.iter().enumerate() {
                    if (*flip > 0.) != flipped {
                        continue;
                    }
                    let spot = crab(index, time);
                    let angle = if flipped {
                        ((*flip / 0.28).clamp(0., 1.)) * PI
                    } else {
                        0.
                    };
                    let hop = (0.52 * (1. - angle.cos()) + 0.28 * angle.sin()).max(0.);
                    poses.push(
                        pose(spot + Vec3::Y * hop, -FRAC_PI_2, 1.) * Mat4::from_rotation_z(angle),
                    );
                }
                frame.send(
                    &self.crab,
                    poses,
                    Some(&crate::crab::pose(time, flipped)),
                    0,
                );
            }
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
        if distance < 32. && !reunion && (game.screen != Screen::Talk || game.story == Story::Hope)
        {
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
        let yaw = bearing(direction.xz());
        for plant in &self.trees {
            let at = plant.at;
            let radius = plant.height;
            let relative = at - eye;
            if relative.length_squared() > if plant.tile < 2 { 91. * 91. } else { 32. * 32. }
                || !frame.visible(at + Vec3::Y * radius * 0.5, radius * 0.68)
            {
                continue;
            }
            if relative.length_squared() < 100.
                && between(eye.xz(), hero.xz(), at.xz()) < radius * 0.56 + 0.55
                && at.y + radius > hero.y + 0.64
            {
                continue;
            }
            poses.push(plant.matrix(yaw));
            if poses.len() == 128 {
                break;
            }
        }
        frame.decorate(&self.leaves, poses, 8);
        frame.decorate(&self.reefs, &[Mat4::IDENTITY], 0);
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
        if !sitting && !reunion {
            let floor = game.surface(hero.xz());
            poses.clear();
            if floor > 0. && !game.climbing {
                let offset = if hero.xz().length() < 40. {
                    0.116
                } else {
                    0.055
                };
                poses.push(pose(vec3(hero.x, floor + offset, hero.z), 0., 1.));
            }
            if distance < 23. {
                poses.push(pose(KID + Vec3::Y * 0.052, 0., 0.87));
            }
            if eye.distance(BELLS[2]) < 34. {
                for index in 0..3 {
                    poses.push(pose(crab(index, time) + Vec3::Y * 0.04, 0., 1.25));
                }
            }
            frame.send(&self.shadow, poses, None, 9);
        }
        frame.batch.end();
        frame.stats
    }
}
