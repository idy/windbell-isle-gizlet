use crate::{audio::Cue, world::*};
use glam::{vec2, vec3, Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, Default)]
pub struct Keys {
    pub walk: Vec2,
    pub look: Vec2,
    pub jump: bool,
    pub hold: bool,
    pub cancel: bool,
    pub shove: bool,
    pub wind: bool,
    pub center: bool,
    pub start: bool,
    pub menu: i32,
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct Save {
    pub begun: bool,
    pub taught: bool,
    pub bridge: bool,
    pub order: Vec<usize>,
    pub shards: u8,
    pub kite: u8,
    pub finished: bool,
    pub safe: usize,
}

impl Save {
    pub fn valid(&self) -> bool {
        self.safe < SAFE.len()
            && self.kite <= 2
            && self.shards < 8
            && self.order.len() <= 3
            && self
                .order
                .iter()
                .enumerate()
                .all(|(index, bell)| *bell < 3 && !self.order[..index].contains(bell))
            && (!self.finished || self.order.len() == 3)
            && (!self.order.contains(&0) || self.bridge)
            && (self.safe < 7 || self.order.len() == 3)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Play,
    Talk,
    Pause,
    Reset,
    Finale,
    Help,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Story {
    Hello,
    Hope,
    Rung(usize),
    Gift,
    Return,
    Ending,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Wheel(usize),
    Kite,
    Mill,
    Tower,
    Crabs,
    Up,
    Empty,
}

pub struct Game {
    pub save: Save,
    pub screen: Screen,
    pub story: Story,
    pub page: usize,
    pub menu: usize,
    pub zh: bool,
    pub sound: bool,
    pub quit: bool,
    pub dirty: bool,
    pub cue: Option<Cue>,
    pub pos: Vec3,
    pub facing: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub speed: f32,
    pub phase: f32,
    pub grounded: bool,
    pub glide: bool,
    pub climbing: bool,
    pub velocity: f32,
    pub stamina: f32,
    pub time: f32,
    pub clock: f32,
    pub tiles: Vec<Slab>,
    pub bottle: Option<usize>,
    pub swing: f32,
    pub still: f32,
    pub pulse: f32,
    pub lift: bool,
    pub dash: f32,
    pub flip: [f32; 3],
    pub shove: f32,
    pub toast: (&'static str, &'static str),
    pub message: f32,
    pub sail_time: f32,
    pub ride: Option<(usize, f32)>,
    pub chosen: usize,
    pub fallen: f32,
    pub near_bell: Option<usize>,
    pub rise: bool,
    pub sunset: f32,
    pub reprise: f32,
    pub wind_dir: Vec2,
    pub dash_dir: Vec2,
    climb_from: Vec2,
    climb_to: Vec3,
    climb_lock: f32,
    grace: f32,
    cooldown: f32,
    knock: Vec2,
    note_delay: f32,
    last_zone: usize,
}
impl Game {
    pub fn new(save: Save, zh: bool) -> Self {
        let mut game = Self {
            save,
            zh,
            screen: Screen::Title,
            story: Story::Hello,
            page: 0,
            menu: 0,
            sound: true,
            quit: false,
            dirty: false,
            cue: None,
            pos: SAFE[0],
            facing: 0.,
            yaw: 0.,
            pitch: 0.26,
            speed: 0.,
            phase: 0.,
            grounded: true,
            glide: false,
            climbing: false,
            velocity: 0.,
            stamina: 6.,
            time: 0.,
            clock: 0.,
            tiles: platforms(),
            bottle: None,
            swing: 0.,
            still: 0.,
            pulse: 0.,
            lift: false,
            dash: 0.,
            flip: [0.; 3],
            shove: 0.,
            toast: ("", ""),
            message: 0.,
            sail_time: 0.,
            ride: None,
            chosen: 0,
            fallen: 0.,
            near_bell: None,
            rise: false,
            sunset: 0.,
            reprise: 0.,
            wind_dir: Vec2::ZERO,
            dash_dir: Vec2::ZERO,
            climb_from: Vec2::ZERO,
            climb_to: Vec3::ZERO,
            climb_lock: 0.,
            grace: 0.,
            cooldown: 0.,
            knock: Vec2::ZERO,
            note_delay: 0.,
            last_zone: 0,
        };
        game.restore();
        game
    }
    pub fn local<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        if self.zh {
            zh
        } else {
            en
        }
    }
    pub fn energy(&self) -> f32 {
        6. + self.save.shards.count_ones() as f32 * 0.5
    }
    pub fn all(&self) -> bool {
        self.save.order.len() == 3
    }
    pub fn rung(&self, index: usize) -> bool {
        self.save.order.contains(&index)
    }
    pub fn region(&self) -> usize {
        if self.screen == Screen::Finale {
            5
        } else {
            region(self.pos)
        }
    }
    pub fn aligned(&self) -> bool {
        self.save.bridge || self.swing.sin().abs() <= (PI * 0.3 / 4.).sin() + 0.00001
    }
    pub fn bridge_angle(&self) -> f32 {
        if self.save.bridge || (self.bottle == Some(1) && self.aligned()) || self.still > 0. {
            0.
        } else {
            self.swing.sin() * 1.36
        }
    }
    pub fn tide(&self) -> f32 {
        1.9 + 0.46 * (self.time * TAU / 12.).sin()
    }
    pub fn active(&self, tile: &Slab) -> bool {
        match tile.kind {
            Tile::Board => {
                self.save.bridge || self.still > 0. || (self.bottle == Some(1) && self.aligned())
            }
            Tile::Shortcut => self.rung(2),
            Tile::Rope => self.rung(1),
            Tile::Reef => self.tide() <= 1.9,
            _ => true,
        }
    }
    pub fn surface(&self, point: Vec2) -> f32 {
        self.tiles
            .iter()
            .filter(|tile| self.active(tile) && tile.covers(point, 0.))
            .fold(base(point), |height, tile| height.max(tile.at.y))
    }
    pub fn restore(&mut self) {
        self.pos = SAFE[self.save.safe];
        self.yaw = match self.save.safe {
            2 | 3 => -FRAC_PI_2,
            5 => FRAC_PI_2,
            _ => 0.,
        };
        self.pitch = match self.save.safe {
            0 => 0.035,
            2 => 0.05,
            _ => 0.24,
        };
        self.facing = self.yaw;
        self.stamina = self.energy();
        self.velocity = 0.;
        self.bottle = None;
        self.grounded = true;
        self.glide = false;
        self.climbing = false;
        self.ride = None;
        self.rise = false;
        self.speed = 0.;
        self.dash = 0.;
        self.knock = Vec2::ZERO;
        self.still = 0.;
        self.flip = [0.; 3];
        self.pulse = 0.;
        self.shove = 0.;
        self.cooldown = 0.;
        self.near_bell = None;
        self.message = 0.;
        self.sail_time = 0.;
        self.grace = 0.;
        self.last_zone = region(self.pos);
        self.chosen = if (1..=3).contains(&self.last_zone) && !self.rung(self.last_zone - 1) {
            self.last_zone - 1
        } else {
            (0..3).find(|index| !self.rung(*index)).unwrap_or(3)
        };
    }
    pub fn tell(&mut self, zh: &'static str, en: &'static str) {
        self.toast = (zh, en);
        self.message = 3.2;
    }
    fn dialog(&mut self, story: Story) {
        self.story = story;
        self.page = 0;
        self.menu = 0;
        self.reprise = 0.;
        self.screen = if story == Story::Ending {
            Screen::Finale
        } else {
            Screen::Talk
        };
        self.message = 0.;
    }
    fn checkpoint(&mut self, index: usize) {
        if self.save.safe != index {
            self.save.safe = index;
            self.dirty = true;
        }
    }
    fn hit(&self, dest: Vec3, limit: f32) -> bool {
        let delta = dest - self.pos;
        if delta.length_squared() > limit * limit || delta.y.abs() > 1.4 {
            return false;
        }
        if delta.xz().length() > 0.72 && delta.xz().normalize().dot(forward(self.facing)) < 0.9063 {
            return false;
        }
        (1..8).all(|step| {
            let ray = self.pos.lerp(dest, step as f32 / 8.);
            !blocked(ray.xz(), ray.y + 0.7) && self.surface(ray.xz()) < ray.y + 1.15
        })
    }
    pub fn source(&self) -> Option<usize> {
        WHEELS
            .iter()
            .position(|wheel| self.pos.distance_squared(*wheel) <= 4.)
    }
    pub fn target(&self) -> Target {
        if self.bottle.is_none() {
            return self.source().map_or(Target::Empty, Target::Wheel);
        }
        if self.grounded {
            if self.hit(KITE, 8.) {
                return Target::Kite;
            }
            if self.pos.x <= -54. && self.hit(SAILS[0], 8.) {
                return Target::Mill;
            }
            if self.all() && self.hit(SAILS[1], 8.) {
                return Target::Tower;
            }
            if (0..3).any(|index| self.flip[index] <= 0. && self.hit(crab(index, self.time), 8.)) {
                return Target::Crabs;
            }
        }
        Target::Up
    }
    fn wind(&mut self) {
        let target = self.target();
        match target {
            Target::Empty => {
                self.cue = Some(Cue::Confirm);
                self.tell(
                    "空瓶 · 靠近系蓝布的风轮",
                    "Empty • stand by a blue windwheel",
                );
                return;
            }
            Target::Wheel(source) => {
                self.bottle = Some(source);
                self.cue = Some(Cue::Take);
                if source == 1 && self.aligned() {
                    self.swing = (self.swing / PI).round() * PI;
                    self.tell("白线连上了！走到对岸", "A perfect fit! Cross the bridge")
                } else if source == 1 && !self.save.bridge {
                    self.tell(
                        "还差一点。放风，等白线对齐",
                        "Release and wait for the white stripe",
                    )
                } else {
                    self.tell("风瓶已满", "You caught the wind")
                };
                return;
            }
            _ => (),
        }
        if self.bottle == Some(1)
            && self.aligned()
            && !self.save.bridge
            && self.pos.x < -46.
            && self.pos.x > -54.
            && self.pos.z.abs() < 1.4
        {
            self.still = 1.;
            self.tell("桥板开始晃了！", "The plank is shaking!");
        }
        self.bottle = None;
        self.cue = Some(Cue::Blow);
        self.pulse = 0.65;
        self.lift = target == Target::Up;
        self.wind_dir = forward(self.facing);
        match target {
            Target::Kite => {
                self.sail_time = 3.;
                if !self.save.taught {
                    self.save.taught = true;
                    self.dirty = true;
                    self.dialog(Story::Hope);
                }
            }
            Target::Mill => {
                self.save.bridge = true;
                self.dirty = true;
                self.still = 0.;
                self.tell("绳扣落下了，桥板已锁平", "The latch holds. Cross freely.");
            }
            Target::Tower => {
                self.save.finished = true;
                self.dirty = true;
                self.save.safe = 0;
                let order = self.save.order.as_slice().try_into().unwrap();
                self.cue = Some(Cue::Finale(order));
                self.sunset = 0.;
                self.dialog(Story::Ending);
            }
            Target::Crabs => {
                for index in 0..3 {
                    if self.hit(crab(index, self.time), 8.) {
                        self.flip[index] = 4.;
                    }
                }
            }
            Target::Up => {
                self.velocity = 12.;
                self.grounded = false;
                self.grace = 0.;
            }
            _ => (),
        }
    }
    fn try_move(&mut self, delta: Vec2, hold: bool) {
        let next = self.pos.xz() + delta;
        if blocked(next, self.pos.y) {
            return;
        }
        let floor = self.surface(next);
        if floor <= self.pos.y + 0.51 {
            self.pos.x = next.x;
            self.pos.z = next.y;
            return;
        }
        let ladder = self.rung(1) && (next.x + 11.15).abs() < 0.84 && (next.y + 65.5).abs() < 0.18;
        if hold
            && self.climb_lock <= 0.
            && self.stamina > 0.
            && (ladder
                || self
                    .tiles
                    .iter()
                    .any(|tile| tile.kind == Tile::Climb && tile.covers(next, 0.01)))
        {
            self.climbing = true;
            self.glide = false;
            self.grounded = false;
            self.climb_from = self.pos.xz();
            let end = next + delta.normalize_or_zero() * 0.52;
            self.climb_to = vec3(end.x, floor, end.y);
        }
    }
    fn motion(&mut self, input: Keys, dt: f32) {
        self.yaw = angle_diff(self.yaw + input.look.x * dt * 2.8);
        self.pitch = (self.pitch + input.look.y * dt * 1.45).clamp(-0.18, 1.05);
        if input.center {
            self.yaw = self.facing;
            self.pitch = 0.26;
        }
        let ahead = forward(self.yaw);
        let move_dir = (ahead * input.walk.y + ahead.perp() * input.walk.x).clamp_length_max(1.);
        if self.climbing {
            if !input.hold || input.cancel || self.stamina <= 0. {
                self.climbing = false;
                self.climb_lock = 0.35;
                self.velocity = 0.;
            } else {
                self.stamina = (self.stamina - dt).max(0.);
                self.pos.y += dt * 2.45;
                self.phase += dt * 9.;
                if self.pos.y >= self.climb_to.y {
                    self.pos = self.climb_to;
                    self.climbing = false;
                    self.grounded = true;
                    self.velocity = 0.;
                }
                return;
            }
        }
        if move_dir.length() > 0.12 && self.dash <= 0. {
            self.facing = bearing(move_dir);
        }
        if input.wind {
            self.wind();
        }
        if self.screen != Screen::Play {
            return;
        }
        if input.cancel {
            if self.grounded && self.cooldown <= 0. {
                self.dash = 0.21;
                self.cooldown = 0.65;
                self.cue = Some(Cue::Dash);
                self.dash_dir = if move_dir.length() > 0.1 {
                    move_dir.normalize()
                } else {
                    forward(self.facing).perp()
                };
            } else {
                self.glide = false;
            }
        }
        if input.shove && self.shove <= 0. {
            self.shove = 0.35;
            self.cue = Some(Cue::Dash);
            for index in 0..3 {
                let spot = crab(index, self.time);
                if self.pos.distance(spot) < 2.35
                    && (spot - self.pos).xz().dot(forward(self.facing)) > 0.
                {
                    self.flip[index] = 2.7;
                    self.cue = Some(Cue::Flip);
                }
            }
        }
        if input.jump && !input.cancel {
            if self.grounded || self.grace > 0. {
                self.velocity = 6.9;
                self.grace = 0.;
                self.grounded = false;
                self.cue = Some(Cue::Jump);
            } else if !self.glide && self.stamina > 0. {
                self.glide = true;
                self.cue = Some(Cue::Glide);
            }
        }
        let vent = self.pos.xz().distance(VENT.xz());
        if self.all()
            && !self.grounded
            && vent < 2.45
            && self.pos.y < 22.5
            && self.pos.y > 4.3
            && !self.rise
        {
            self.rise = true;
            self.glide = true;
            self.velocity = 8.;
            self.tell(
                "沿风道升起，朝大钟滑翔",
                "Ride the current. Glide to the bell.",
            );
        }
        if self.rise {
            self.pos.x += (VENT.x - self.pos.x) * dt * 5.;
            self.pos.z += (VENT.z - self.pos.z) * dt * 5.;
            self.velocity = 8.;
            self.glide = true;
            if self.pos.y >= 23.1 {
                self.rise = false;
                self.velocity = 0.;
                self.stamina = self.energy();
                self.yaw = 0.;
                self.facing = 0.;
                self.pitch = 0.48;
            }
        } else {
            let mut speed = if self.glide {
                forward(self.facing) * 5.
            } else {
                move_dir * 4.9
            };
            if self.dash > 0. {
                speed = self.dash_dir * 9.4;
            }
            speed += self.knock;
            self.knock *= (-dt * 6.).exp();
            self.speed = speed.length();
            self.phase += dt * self.speed * 2.75;
            let delta = speed * dt;
            self.try_move(vec2(delta.x, 0.), input.hold);
            if !self.climbing {
                self.try_move(vec2(0., delta.y), input.hold)
            }
            if self.climbing {
                return;
            }
            self.velocity -= 18. * dt;
            if (-54.0..-46.0).contains(&self.pos.x)
                && self.pos.z.abs() < 10.
                && !self.save.bridge
                && self.still <= 0.
                && !(self.bottle == Some(1) && self.aligned())
            {
                self.glide = false;
                self.velocity = self.velocity.min(-4.);
                self.tell(
                    "乱流太强，先在桥头停稳风轮",
                    "Stop the wheel to calm the gusts",
                );
            }
            if self.glide {
                self.velocity = self.velocity.max(-1.);
                self.stamina = (self.stamina - dt).max(0.);
                if self.stamina <= 0. {
                    self.glide = false;
                }
            }
        }
        let floor = self.surface(self.pos.xz());
        self.pos.y += self.velocity * dt;
        if self.velocity <= 0. && self.pos.y <= floor + if self.grounded { 0.53 } else { 0. } {
            if !self.grounded && self.velocity < -3. && self.cue.is_none() {
                self.cue = Some(Cue::Land)
            }
            self.grounded = true;
            self.glide = false;
            self.velocity = 0.;
            self.pos.y = floor;
            self.stamina = (self.stamina + self.energy() * dt).min(self.energy());
        } else {
            if self.grounded {
                self.grace = 0.1;
            }
            self.grounded = false;
        }
        if self.pos.y < self.tide().min(1.72)
            || (self.pos.x > 46.
                && self.pos.x < 61.
                && self.pos.z > 10.5
                && self.pos.y < self.tide())
        {
            self.restore();
            self.fallen = 0.6;
            self.cue = Some(Cue::Splash);
            self.tell("回到安全台 · 再借一阵风", "Back on dry land. Try again!");
        }
    }
    fn encounters(&mut self) {
        if !self.grounded {
            self.near_bell = None;
        }
        for index in 0..3 {
            if self.flip[index] <= 0.
                && self.dash <= 0.
                && self.pos.distance(crab(index, self.time)) < 1.04
                && self.knock.length() < 1.
            {
                self.knock = vec2(-16., 0.);
                self.cue = Some(Cue::Flip);
                self.tell("等螃蟹排好，一口气吹翻", "Line them up and blow them over!");
            }
        }
        if !self.grounded {
            return;
        }
        for (index, spot) in SAFE.iter().enumerate() {
            if self.pos.distance(*spot) >= 2.35 {
                continue;
            }
            if index == 3
                && !self.tiles.iter().any(|tile| {
                    tile.kind == Tile::Plank
                        && tile.covers(spot.xz(), 0.)
                        && tile.covers(self.pos.xz(), 0.)
                })
            {
                continue;
            }
            self.checkpoint(index);
        }
        for (index, spot) in SHARDS.iter().enumerate() {
            if self.save.shards & (1 << index) == 0 && self.pos.distance(*spot) < 1.3 {
                self.save.shards |= 1 << index;
                self.dirty = true;
                self.cue = Some(Cue::Pickup);
                self.tell(
                    "风之碎片 · 体力上限增加半秒",
                    "Wind shard • half a second more",
                );
            }
        }
        if self.save.kite == 0 && self.pos.distance(SMALL) < 1.25 {
            self.save.kite = 1;
            self.dirty = true;
            self.cue = Some(Cue::Pickup);
            self.tell(
                "找到了小鲸！送回栈桥吧",
                "A little whale! Return it to the pier.",
            );
        }
        if self.save.kite == 1 && self.pos.distance(KID) < 2.45 {
            self.save.kite = 2;
            self.dirty = true;
            self.dialog(Story::Gift);
            return;
        }
        if self.save.finished && self.pos.distance(KID) < 1.7 && self.note_delay <= 0. {
            self.dialog(Story::Return);
            return;
        }
        let near = BELLS.iter().position(|bell| self.pos.distance(*bell) < 1.6);
        if let Some(index) = near {
            if index == 0 && !self.save.bridge {
                self.tell("先向橙帆放风，扣住木桥", "Blow into the orange sail first");
                return;
            }
            if self.near_bell != near {
                self.cue = Some(Cue::Bell(index));
            }
            if !self.rung(index) {
                self.save.order.push(index);
                self.dirty = true;
                self.checkpoint([3, 4, 5][index]);
                self.chosen = (0..3).find(|other| !self.rung(*other)).unwrap_or(3);
                self.dialog(Story::Rung(index));
            }
        }
        self.near_bell = near;
    }
    fn next_scene(&mut self) {
        self.page += 1;
        if self.page < self.lines().len() {
            return;
        }
        self.screen = Screen::Play;
        self.note_delay = 3.;
        match self.story {
            Story::Rung(index) => {
                self.tell(
                    "长索绷紧了 · 从铃下乘索回山口",
                    "The line leads back to the pass",
                );
                self.near_bell = Some(index);
            }
            Story::Gift | Story::Return if self.save.finished => {
                self.cue = Some(Cue::Finale(self.save.order.as_slice().try_into().unwrap()));
                self.dialog(Story::Ending);
            }
            Story::Ending => {
                self.restore();
                self.sunset = 0.;
                self.pos = SAFE[1];
                self.checkpoint(1);
                self.tell("通关 · 海岛再次开放", "Clear • free exploration");
            }
            Story::Hope => {
                self.chosen = 0;
                self.tell(
                    "沿环岛小径出发 · 暂停可选路线",
                    "Choose any route on the pause map",
                );
            }
            _ => (),
        }
    }
    pub fn update(&mut self, keys: Keys, dt: f32) {
        self.cue = None;
        self.clock += dt;
        match self.screen {
            Screen::Title | Screen::Pause | Screen::Reset | Screen::Help => {
                self.menu_update(keys);
                return;
            }
            Screen::Talk | Screen::Finale => {
                if self.story == Story::Ending {
                    self.sunset = (self.sunset + dt * 0.38).min(1.);
                    self.reprise += dt;
                }
                if self.story == Story::Hope {
                    self.sail_time = (self.sail_time - dt).max(0.);
                }
                if keys.jump || keys.wind {
                    self.next_scene()
                }
                return;
            }
            Screen::Play => (),
        }
        if keys.start {
            self.screen = Screen::Pause;
            self.menu = 0;
            self.dirty = true;
            self.cue = Some(Cue::Confirm);
            return;
        }
        self.time += dt;
        for timer in [
            &mut self.still,
            &mut self.pulse,
            &mut self.dash,
            &mut self.shove,
            &mut self.cooldown,
            &mut self.message,
            &mut self.fallen,
            &mut self.sail_time,
            &mut self.note_delay,
            &mut self.climb_lock,
            &mut self.grace,
        ] {
            *timer = (*timer - dt).max(0.);
        }
        for time in &mut self.flip {
            *time = (*time - dt).max(0.);
        }
        if self.bottle != Some(1) && self.still <= 0. {
            self.swing = (self.swing + dt * PI / 4.) % TAU;
        }
        if let Some((index, progress)) = self.ride {
            let step = (progress + dt / 3.6).min(1.);
            self.pos = sky_line(index, step);
            self.yaw = bearing((sky_line(index, step + 0.01) - self.pos).xz());
            self.facing = self.yaw;
            self.pitch = 0.4;
            if step >= 1. {
                self.checkpoint(6);
                self.restore();
            } else {
                self.ride = Some((index, step));
            }
            return;
        }
        if let Some(index) = self.near_bell {
            if keys.shove
                && self.grounded
                && self.pos.distance(BELLS[index]) < 1.6
                && self.rung(index)
            {
                self.ride = Some((index, 0.));
                self.glide = true;
                self.grounded = false;
                self.cue = Some(Cue::Glide);
                return;
            }
        }
        self.motion(keys, dt);
        if self.screen != Screen::Play {
            return;
        }
        self.encounters();
        let zone = self.region();
        if zone != self.last_zone {
            self.last_zone = zone;
            if (1..=3).contains(&zone) && !self.rung(zone - 1) {
                self.chosen = zone - 1;
            }
        }
        if !self.save.taught && self.pos.z < 48. {
            self.pos.z = 48.;
            self.tell("先让栈桥上的鲸鱼飞起来", "Help the whale on the pier first");
        }
    }
}

impl Game {
    pub fn lines(&self) -> &'static [(&'static str, &'static str)] {
        match self.story{
            Story::Hello=>&[
                ("它以前能游到山那头。现在我跑得再快，它也只肯贴着木板。","It used to swim over the mountain. Now it just scrapes along the boards."),
                ("昨晚风暴太大，妈妈把港口的风都锁进风轮里。天晴了，船却回不了家。","Mum locked the wind in the wheels to stop last night's storm. Now her boat can't get home."),
                ("你的瓶子在唱歌！能借一阵风给它吗？先试试旁边系蓝布的小风轮。","Your bottle is singing! Can we borrow a gust from that little wheel with the blue ribbon?"),
            ],
            Story::Hope=>&[
                ("看，它飞起来了！……又落下了。瓶子里只能装一阵风，对吧？","Look, it's flying! Oh... it fell again. Just one gust fits in there, doesn't it?"),
                ("岛上有三根风索。磨坊、白瀑和海堤各有一枚铃。敲响它们，山口就会起风。","Three lines run from the mill, falls and causeway. Ring each bell to wake the updraft."),
                ("去敲山上的大钟吧。只要鲸鱼飞得够高，妈妈就看得见回家的路。","Sound the great bell. If the whale flies high enough, Mum will see the way home."),
            ],
            Story::Rung(0)=>&[
                ("低沉的铃声钻过木板。风车底下，有一行用白漆写的小字。","A deep note travels through the planks. A line in white paint catches your eye."),
                ("「给小满：风暴过后，先听最远的风。它会把想念送回家。」","“For Minnow. After the storm, listen for the farthest wind. It'll bring us home.”"),
            ],
            Story::Rung(1)=>&[
                ("白瀑的声音忽然轻了。红绸里缝着半张航海图，画着一大一小两条鲸。","The falls grow quiet. A chart stitched into the ribbon shows two whales, big and small."),
                ("「小的那条走丢了，就去磨坊屋脊找。它总爱在那儿等你。」","“If the little one strays, look on the mill roof. That's where it waits for you.”"),
            ],
            Story::Rung(_)=>&[
                ("清脆的高音越过潮池，海面上闪了一下。是远处的一面镜子！","A bright chime skips across the pools. A mirror flashes far out at sea!"),
                ("三短一长。小满说过，那是妈妈每次进港前打的信号。","Three short flashes and one long one. Minnow said that's how Mum says she's coming home."),
            ],
            Story::Gift=>&[("它也回来了！我把两根线系在一起，这次谁也不会走丢。","You found it! I'll tie the strings together. Neither will ever be lost again.")],
            Story::Return=>&[("想再听一次你带回来的风吗？把线给我，我们再放一次吧。","Want to hear the wind you brought back? Give me the line. Let's fly again.")],
            Story::Ending if self.save.kite==2=>&[
                ("大钟接住你的三声铃。第四声响起，整座海港的帆都鼓了起来。","The great bell repeats your three notes. At the fourth, every sail fills with wind."),
                ("三短一长。小满用力挥着手，直到一双熟悉的手接过了线。","Three short, one long. Minnow waves until a familiar pair of hands takes the line."),
                ("你看，小的那只游得更快。","Look! The little one swims faster."),
            ],
            Story::Ending=>&[
                ("大钟接住你的三声铃。第四声响起，整座海港的帆都鼓了起来。","The great bell repeats your three notes. At the fourth, every sail fills with wind."),
                ("三短一长。一条船循着鲸鱼回到栈桥。小满扑进了妈妈怀里。","Three short, one long. A boat follows the whale to the pier. Minnow runs into Mum's arms."),
                ("它又游到山那头了。等找到小的那只，我们再一起放吧。","It swam over the mountain again. Let's fly both when we find the little one."),
            ],
        }
    }
    pub fn menu_list(&self) -> &'static [&'static str] {
        match (self.screen, self.zh) {
            (Screen::Title, true) if self.save.begun => {
                &["继续旅程", "重新启程", "English", Self::QUIT_ZH]
            }
            (Screen::Title, false) if self.save.begun => {
                &["Continue", "New journey", "简体中文", Self::QUIT_EN]
            }
            (Screen::Title, true) => &["启程", "English", Self::QUIT_ZH],
            (Screen::Title, false) => &["Set sail", "简体中文", Self::QUIT_EN],
            (Screen::Pause, true) if self.sound => &[
                "继续旅程",
                "切换航向",
                "回安全台",
                "操作指南",
                "声音　开",
                "回到标题",
            ],
            (Screen::Pause, true) => &[
                "继续旅程",
                "切换航向",
                "回安全台",
                "操作指南",
                "声音　关",
                "回到标题",
            ],
            (Screen::Pause, false) if self.sound => &[
                "Resume",
                "Next route",
                "Safe ledge",
                "Controls",
                "Audio on",
                "Title",
            ],
            (Screen::Pause, false) => &[
                "Resume",
                "Next route",
                "Safe ledge",
                "Controls",
                "Audio off",
                "Title",
            ],
            (Screen::Reset, true) => &["保留进度", "重新启程"],
            (Screen::Reset, false) => &["Keep save", "Start over"],
            (Screen::Help, true) => &["知道了"],
            (Screen::Help, false) => &["Got it"],
            _ => &[],
        }
    }
    const QUIT_ZH: &'static str = if cfg!(target_arch = "wasm32") {
        "切换声音"
    } else {
        "退出"
    };
    const QUIT_EN: &'static str = if cfg!(target_arch = "wasm32") {
        "Toggle sound"
    } else {
        "Quit"
    };
    pub fn begin(&mut self) {
        self.save = Save {
            begun: true,
            ..Save::default()
        };
        self.dirty = true;
        self.restore();
        self.dialog(Story::Hello);
    }
    fn menu_update(&mut self, keys: Keys) {
        let count = self.menu_list().len();
        if keys.menu != 0 {
            self.menu = (self.menu as i32 + keys.menu).rem_euclid(count as i32) as usize;
            self.cue = Some(Cue::Confirm);
        }
        if keys.cancel || (keys.start && self.screen != Screen::Title) {
            self.screen = match self.screen {
                Screen::Help => Screen::Pause,
                Screen::Pause => Screen::Play,
                _ => Screen::Title,
            };
            self.menu = 0;
            return;
        }
        if !keys.jump && !keys.start {
            return;
        }
        self.cue = Some(Cue::Confirm);
        let selected = self.menu;
        self.menu = 0;
        match self.screen {
            Screen::Title => {
                if selected == count - 1 {
                    if cfg!(target_arch = "wasm32") {
                        self.sound = !self.sound;
                    } else {
                        self.quit = true
                    }
                } else if selected == count - 2 {
                    self.zh = !self.zh;
                } else if selected == 1 {
                    self.screen = Screen::Reset;
                } else if self.save.begun {
                    self.restore();
                    self.screen = Screen::Play;
                } else {
                    self.begin();
                }
            }
            Screen::Reset => {
                if selected == 1 {
                    self.begin()
                } else {
                    self.screen = Screen::Title
                }
            }
            Screen::Help => self.screen = Screen::Pause,
            Screen::Pause => match selected {
                0 => self.screen = Screen::Play,
                1 => {
                    for _ in 0..4 {
                        self.chosen = (self.chosen + 1) % 4;
                        if self.chosen == 3 || !self.rung(self.chosen) || self.all() {
                            break;
                        }
                    }
                    self.menu = 1;
                }
                2 => {
                    self.restore();
                    self.screen = Screen::Play;
                }
                3 => self.screen = Screen::Help,
                4 => {
                    self.sound = !self.sound;
                    self.menu = 4;
                }
                _ => self.screen = Screen::Title,
            },
            _ => (),
        }
    }
    pub fn objective(&self) -> (Vec3, &'static str) {
        let (spot, zh, en) = if !self.save.taught {
            if self.bottle.is_some() {
                (KITE, "面向鲸鱼，放风", "Face the whale and release")
            } else {
                (
                    WHEELS[0],
                    "靠近蓝布风轮，借一阵风",
                    "Catch wind by the blue ribbon",
                )
            }
        } else if self.save.finished && self.save.kite == 2 {
            (
                KID,
                "自由探索 · 找小满重看结局",
                "Explore • visit Minnow to replay",
            )
        } else if self.save.finished && self.save.kite == 1 {
            (KID, "送小鲸回栈桥", "Bring the little whale home")
        } else if self.save.finished && self.chosen == 3 {
            (
                SMALL,
                "自由探索 · 去磨坊屋脊找小鲸",
                "Find the little whale on the roof",
            )
        } else if self.all() && self.chosen == 3 {
            if self.over_landing() {
                (SPIRE, "收翼，落到钟楼石台", "Fold your wing to land")
            } else if !self.grounded && self.pos.y > 8. {
                (
                    SPIRE,
                    "滑向大钟，留一阵风",
                    "Glide to the bell • keep your gust",
                )
            } else if self.pos.y > 13. && self.pos.z < 3. {
                if self.bottle.is_none() {
                    (
                        if self.pos.y < 17.8 {
                            WHEELS[6]
                        } else {
                            WHEELS[7]
                        },
                        "在钟楼补风",
                        "Refill at the bell tower",
                    )
                } else if self.pos.y < 17.8 {
                    (
                        vec3(12., 15., 0.),
                        "沿右边的石阶登顶",
                        "Take the stairs on the right",
                    )
                } else {
                    (SAILS[1], "对准钟槌的橙帆放风", "Blow the orange sail")
                }
            } else if self.pos.y > 8. && self.pos.xz().distance(VENT.xz()) < 10. {
                (SPIRE, "展翼，滑向大钟", "Glide to the great bell")
            } else if self.bottle.is_none() {
                (
                    WHEELS[5],
                    "三铃齐鸣 · 在山口借风",
                    "Three bells • bottle wind at the pass",
                )
            } else {
                (VENT, "跳进风道，升到最高处", "Jump into the updraft")
            }
        } else {
            match self.chosen {
                0 if self.save.bridge => (BELLS[0], "旧磨坊 · 触碰风铃", "Mill • touch the bell"),
                0 if self.pos.x <= -54. && self.bottle.is_none() => {
                    (WHEELS[2], "在对岸补风", "Refill at the second wheel")
                }
                0 if self.pos.x <= -54. => (SAILS[0], "对准橙帆放风", "Blow into the orange sail"),
                0 if self.bottle == Some(1) && self.aligned() => (
                    SAILS[0],
                    "踏白线过桥，朝橙帆放风",
                    "Cross the stripe and blow the sail",
                ),
                0 if self.bottle.is_some() => (
                    WHEELS[1],
                    "放风，再等桥板转平",
                    "Release • wait for the stripe",
                ),
                0 => (
                    WHEELS[1],
                    "旧磨坊 · 白线对齐时收风",
                    "Mill • catch when the stripe aligns",
                ),
                1 if self.pos.z < -58. || self.glide => (
                    BELLS[1],
                    "白瀑崖 · 飞向红绸",
                    "Falls • fly towards the red silk",
                ),
                1 if self.bottle.is_none() && !self.climbing && self.pos.y < 6. => (
                    WHEELS[3],
                    "白瀑崖 · 松根下借风",
                    "Falls • borrow wind by the roots",
                ),
                1 if self.pos.y < 9. && self.pos.z > -46. => (
                    vec3(-14., 10.2, -44.),
                    "向岩壁按住跳跃键攀爬",
                    "Hold jump against the cliff",
                ),
                1 => (
                    BELLS[1],
                    "跃出崖边，借风展翼",
                    "Leap • release wind • glide",
                ),
                2 if self.pos.x < 46. && self.bottle.is_none() => (
                    WHEELS[4],
                    "潮汐堤 · 借风或等退潮",
                    "Causeway • catch wind or wait",
                ),
                2 => (
                    BELLS[2],
                    "吹翻石蟹或从右侧跳过",
                    "Blow crabs over or hop the reefs",
                ),
                _ => (KID, "栈桥 · 探望小满", "Pier • visit Minnow"),
            }
        };
        (spot, self.local(zh, en))
    }
    fn over_landing(&self) -> bool {
        self.glide
            && !self.rise
            && self.pos.y > 14.5
            && (self.pos.x - SPIRE.x).abs() < 5.6
            && (if self.bottle.is_some() {
                -11.5..-1.4
            } else {
                -11.5..1.9
            })
            .contains(&self.pos.z)
    }
    pub fn hint(&self) -> &'static str {
        let (zh, en) = if self.ride.is_some() {
            ("乘风索", "Sky line")
        } else if self.near_bell.is_some() {
            ("X  乘索回山口", "X  Ride to pass")
        } else if self.climbing
            || (self.rung(1)
                && (self.pos.x + 11.15).abs() < 1.1
                && (self.pos.z + 65.5).abs() < 2.
                && self.pos.y < 9.)
        {
            ("按住 A  攀爬", "Hold A  Climb")
        } else if self.rise {
            ("乘风上升", "Ride the wind")
        } else if self.glide && (self.bottle.is_none() || self.over_landing()) {
            ("B  收翼", "B  Fold")
        } else {
            match self.target() {
                Target::Wheel(_) => ("Y  收风", "Y  Catch"),
                Target::Empty if self.grounded => ("A  跳跃", "A  Jump"),
                Target::Empty => ("A  展翼", "A  Glide"),
                Target::Up => ("Y  向上借风", "Y  Lift"),
                _ => ("Y  向前吹", "Y  Blow"),
            }
        };
        self.local(zh, en)
    }
}
