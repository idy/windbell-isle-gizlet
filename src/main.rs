mod audio;
mod crab;
mod expression;
mod game;
mod gpu;
mod landscape;
mod mesh;
mod motion;
#[cfg(test)]
mod playthrough;
mod props;
mod render;
mod saves;
mod scenery;
mod sun;
mod ui;
mod world;

use crate::{
    audio::Music,
    game::{Game, Keys, Screen, Story},
    render::{Stats, View},
    ui::{Panel, Ui},
    world::*,
};
use gizlet_device_input::{Button, Input, BUTTONS};
use glam::{vec2, Vec3Swizzles};
use raylib_sys::{self as ray, Color, ConfigFlags as Flag, Rectangle, Vector2};
#[cfg(not(target_os = "emscripten"))]
use std::path::PathBuf;
use std::{env, ffi::CString};

#[cfg(target_os = "macos")]
extern "C" {
    fn glfwInitHint(hint: i32, value: i32);
}
#[cfg(target_os = "emscripten")]
extern "C" {
    fn emscripten_set_main_loop_arg(
        callback: extern "C" fn(*mut std::ffi::c_void),
        pointer: *mut std::ffi::c_void,
        fps: i32,
        simulate: i32,
    );
}

struct Controls {
    device: Input,
    previous: [bool; BUTTONS],
    menu: i32,
    keyboard: bool,
    touch: bool,
}
impl Controls {
    fn read(&mut self, time: f64) -> Keys {
        use Button::*;
        let frame = self.device.read(time);
        self.keyboard = frame.keyboard_is_gamepad && !self.touch;
        let pressed = |button: Button| {
            frame.presses[button as usize]
                || (frame.mapped.down(button) && !self.previous[button as usize])
        };
        let axis = |negative: Button, positive: Button| {
            (i32::from(frame.active(positive)) - i32::from(frame.active(negative))) as f32
        };
        let [(left, vertical), (horizontal, tilt)] = frame.mapped.sticks;
        let walk = vec2(left + axis(Left, Right), -vertical + axis(Down, Up)).clamp_length_max(1.);
        let menu = if walk.y > 0.48 {
            -1
        } else if walk.y < -0.48 {
            1
        } else {
            0
        };
        let keys = Keys {
            walk,
            look: vec2((horizontal + axis(L1, R1)).clamp(-1., 1.), tilt),
            jump: pressed(A),
            hold: frame.active(A),
            cancel: pressed(B),
            shove: pressed(X),
            wind: pressed(Y),
            center: pressed(Select),
            start: pressed(Start),
            menu: if menu != self.menu { menu } else { 0 },
        };
        self.previous = frame.mapped.buttons;
        self.menu = menu;
        keys
    }
}

struct App {
    game: Game,
    view: View,
    ui: Ui,
    input: Controls,
    music: Option<Music>,
    saves: saves::Writer,
    canvas: ray::RenderTexture,
    title: ray::Texture,
    ending: ray::Texture,
}

fn panel(game: &Game, keyboard: bool) -> Panel<'_> {
    let mut display = Panel {
        zh: game.zh,
        order: &game.save.order,
        shards: game.save.shards.count_ones() as u8,
        full: game.bottle.is_some(),
        stamina: game.stamina / game.energy(),
        time: game.clock,
        kite: game.save.kite,
        selected: game.menu,
        options: game.menu_list(),
        bearing: f32::NAN,
        map_pos: [0.5 + game.pos.x * 0.0053, 0.524 + game.pos.z * 0.0055],
        ..Default::default()
    };
    let local = |zh: &'static str, en: &'static str| game.local(zh, en);
    let confirm = if keyboard {
        local("回车  继续", "Enter  Next")
    } else {
        local("A  继续", "A  Next")
    };
    match game.screen {
        Screen::Title => {
            display.body = local("栈桥上的鲸鱼", "The Whale on the Pier");
            display.hint = if keyboard {
                local("方向键选择   回车确认", "Arrows to select   Enter to start")
            } else {
                local("方向键选择   A 确认", "D-pad   A Confirm")
            };
        }
        Screen::Talk | Screen::Finale => {
            display.kind = if game.screen == Screen::Finale { 4 } else { 2 };
            display.heading = match game.story {
                Story::Rung(0) => local("低音 · 旧磨坊", "Old Mill"),
                Story::Rung(1) => local("中音 · 白瀑崖", "Veil Falls"),
                Story::Rung(_) => local("高音 · 潮汐堤", "Tideway"),
                Story::Ending if game.page == 2 => local("风铃屿 · 终", "Windbell Isle • Fin"),
                Story::Ending => local("归航", "Homeward"),
                _ => local("小满", "Minnow"),
            };
            let (zh, en) = game.lines()[game.page];
            display.body = local(zh, en);
            display.hint = if game.story == Story::Ending && game.page == 2 {
                local("继续探索", "Explore")
            } else {
                confirm
            };
        }
        Screen::Play => {
            display.kind = 1;
            let (dest, objective) = game.objective();
            display.heading = objective;
            if dest.xz().distance(game.pos.xz()) > 1.15 {
                display.bearing = angle_diff(bearing((dest - game.pos).xz()) - game.yaw);
            }
            if game.message > 0. {
                display.body = local(game.toast.0, game.toast.1);
            }
            display.hint = if keyboard {
                match game.hint() {
                    "Y  收风" => "U  收风",
                    "Y  Catch" => "U  Catch",
                    "Y  向前吹" => "U  向前吹",
                    "Y  Blow" => "U  Blow",
                    "Y  向上借风" => "U  向上借风",
                    "Y  Lift" => "U  Lift",
                    "A  跳跃" => "空格  跳跃    P  地图",
                    "A  Jump" => "Space Jump    P Map",
                    "A  展翼" => "空格  展翼",
                    "A  Glide" => "Space  Glide",
                    "B  收翼" => "J  收翼",
                    "B  Fold" => "J  Fold",
                    "X  乘索回山口" => "I  乘索回山口",
                    "X  Ride to pass" => "I  Ride to pass",
                    "按住 A  攀爬" => "按住空格  攀爬",
                    "Hold A  Climb" => "Hold Space  Climb",
                    other => other,
                }
            } else {
                game.hint()
            };
        }
        Screen::Pause => {
            display.kind = 3;
            display.heading = local("环岛航路", "Island routes");
            display.body = game.objective().1;
            display.hint = if keyboard {
                local(
                    "回车 确认    P 继续    Q / E 转镜    U 风瓶",
                    "Enter Select    P Resume    Q / E Look    U Wind",
                )
            } else {
                local("A 选择    B 返回    Y 风瓶", "A Select    B Back    Y Wind")
            };
        }
        Screen::Reset => {
            display.kind = 5;
            display.heading = local("从头启程", "New journey");
            display.body = local(
                "重新启程会替换当前存档。",
                "Starting again replaces your current journey.",
            );
            display.hint = confirm;
        }
        Screen::Help => {
            display.kind = 5;
            display.heading = local("旅人的手记", "Traveler’s notes");
            display.body = if keyboard {
                local("方向键或 WASD 移动，Q / E 转镜，R / F 俯仰，O 回正。空格跳，空中再按展翼，贴岩壁按住攀爬。J 闪避或松手，I 推击或乘索。U 在蓝布旁收风，面向目标吹风，空中向上托。P 存档看地图。","Arrows or WASD move. Q/E turn, R/F tilt, O recenter. Space jumps, glides in air, or climbs when held against rough rock. J dodges or drops, I shoves or rides. U catches wind at blue wheels, blows at targets or boosts in air. P saves and shows the map.")
            } else {
                local("左摇杆移动，右摇杆转镜，Select 回正。A 跳跃，再按展翼，贴岩壁按住攀爬。B 闪避或松手，X 推击或乘索。Y 在蓝布旁收风，面向目标吹风，空中向上托。Start 存档看地图。","Left stick moves, right looks, Select recenters. A jumps, glides or climbs when held. B dodges or drops. X shoves or rides. Y catches wind at blue wheels, blows at targets or lifts in air. Start saves and opens the map.")
            };
            display.hint = confirm;
        }
    }
    display
}

fn wallpaper(texture: ray::Texture, width: f32, height: f32) {
    let scale = (width / texture.width as f32).max(height / texture.height as f32);
    let span = width / scale;
    let source = Rectangle {
        x: (texture.width as f32 - span) * 0.68,
        y: (texture.height as f32 - height / scale) * 0.5,
        width: span,
        height: height / scale,
    };
    unsafe {
        ray::DrawTexturePro(
            texture,
            source,
            Rectangle {
                x: 0.,
                y: 0.,
                width,
                height,
            },
            Vector2::default(),
            0.,
            Color::WHITE,
        );
    }
}

impl App {
    fn new(check: bool) -> Self {
        let (writer, save) = saves::Writer::open(check);
        let zh = !env::var("GIZLET_LANG")
            .unwrap_or_default()
            .starts_with("en");
        let game = Game::new(save, zh);
        let input = Controls {
            device: Input::default(),
            previous: [false; BUTTONS],
            menu: 0,
            keyboard: !cfg!(feature = "gizlet-os"),
            touch: env::var("WIND_TOUCH").is_ok_and(|value| value == "1"),
        };
        let (canvas, title, ending) = unsafe {
            let width = if cfg!(feature = "gizlet-os")
                || env::var_os("WIND_LITE").is_some()
                || env::var_os("WIND_PROFILE").is_some()
            {
                448
            } else if cfg!(target_arch = "wasm32") {
                1024
            } else {
                1792
            };
            let canvas = ray::LoadRenderTexture(width, width * 3 / 4);
            ray::SetTextureFilter(
                canvas.texture,
                ray::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
            );
            let title = ray::LoadTexture(c"assets/title.png".as_ptr());
            let ending = ray::LoadTexture(c"assets/ending.png".as_ptr());
            assert!(title.id != 0 && ending.id != 0 && canvas.id != 0);
            (canvas, title, ending)
        };
        Self {
            view: View::new(&game, canvas.texture.width == 448),
            game,
            input,
            canvas,
            title,
            ending,
            ui: Ui::new(),
            music: (!check).then(Music::new),
            saves: writer,
        }
    }
    fn tick(&mut self) {
        let mut keys = self.input.read(unsafe { ray::GetTime() });
        let elapsed = unsafe { ray::GetFrameTime() }.clamp(0.001, 0.08);
        let steps = (elapsed * 60. - 0.01).ceil().max(1.) as usize;
        for _ in 0..steps {
            self.game.update(keys, elapsed / steps as f32);
            if let (Some(music), Some(cue)) = (&mut self.music, self.game.cue) {
                music.play(cue);
            }
            keys = Keys {
                walk: keys.walk,
                look: keys.look,
                hold: keys.hold,
                ..Default::default()
            };
        }
        if let Some(music) = &mut self.music {
            music.update(
                self.game.region(),
                matches!(self.game.screen, Screen::Pause | Screen::Help),
                self.game.sound,
            );
        }
        if self.game.dirty {
            self.saves.write(&self.game.save);
            self.game.dirty = false;
        }
        if self.saves.failed() {
            self.game
                .tell("存档写入失败", "Could not save your journey");
        }
    }
    fn draw(&mut self, capture: Option<&str>) -> Stats {
        let mut stats = Stats::default();
        let ending =
            self.game.screen == Screen::Finale && self.game.save.kite == 2 && self.game.page == 2;
        let front = matches!(self.game.screen, Screen::Title | Screen::Reset);
        let paused = matches!(self.game.screen, Screen::Pause | Screen::Help);
        unsafe {
            if !front && !paused && !ending {
                ray::BeginTextureMode(self.canvas);
                ray::ClearBackground(Color::SKYBLUE);
                stats = self.view.draw(&self.game);
                ray::EndTextureMode();
            }
            ray::BeginDrawing();
            ray::ClearBackground(Color::new(9, 36, 56, 255));
            let width = ray::GetScreenWidth() as f32;
            let height = ray::GetScreenHeight() as f32;
            ray::rlDisableColorBlend();
            if front || ending {
                wallpaper(if ending { self.ending } else { self.title }, width, height);
            } else if self.game.screen != Screen::Pause {
                let source_width = self.canvas.texture.width as f32;
                let source_height = self.canvas.texture.height as f32;
                let scale = (width / source_width).min(height / source_height);
                let dest = Rectangle {
                    x: (width - source_width * scale) * 0.5,
                    y: (height - source_height * scale) * 0.5,
                    width: source_width * scale,
                    height: source_height * scale,
                };
                ray::DrawTexturePro(
                    self.canvas.texture,
                    Rectangle {
                        x: 0.,
                        y: 0.,
                        width: source_width,
                        height: -source_height,
                    },
                    dest,
                    Vector2::default(),
                    0.,
                    Color::WHITE,
                );
            }
            ray::rlDrawRenderBatchActive();
            ray::rlEnableColorBlend();
            let mut hud = panel(&self.game, self.input.keyboard);
            if self.saves.read_failed() && matches!(self.game.screen, Screen::Title | Screen::Pause)
            {
                hud.hint = self.game.local(
                    "读档失败 · 本次不会覆盖存档",
                    "Save unavailable • progress protected",
                );
            }
            stats.vertices = self.ui.draw(&hud)
                + if self.game.screen == Screen::Pause {
                    0
                } else {
                    4
                };
            if let Some(file) = capture {
                ray::rlDrawRenderBatchActive();
                let shot = ray::LoadImageFromScreen();
                if file.ends_with(".rgba") {
                    assert_eq!(
                        shot.format,
                        ray::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32
                    );
                    let pixels = std::slice::from_raw_parts(
                        shot.data.cast::<u8>(),
                        (shot.width * shot.height * 4) as usize,
                    );
                    std::fs::write(file, pixels).unwrap();
                } else {
                    let path = CString::new(file).unwrap();
                    assert!(ray::ExportImage(shot, path.as_ptr()));
                }
                ray::UnloadImage(shot);
            }
            ray::EndDrawing();
        }
        stats
    }
}
impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            ray::UnloadRenderTexture(self.canvas);
            ray::UnloadTexture(self.title);
            ray::UnloadTexture(self.ending);
        }
    }
}
#[cfg(target_os = "emscripten")]
extern "C" fn animation(app: *mut std::ffi::c_void) {
    let game = unsafe { &mut *app.cast::<App>() };
    game.tick();
    game.draw(None);
}

fn start() {
    let directory = env::current_exe().ok();
    if !std::path::Path::new("assets/title.png").exists() {
        if let Some(root) = directory.as_ref().and_then(|file| {
            file.ancestors()
                .find(|parent| parent.join("assets/title.png").exists())
        }) {
            env::set_current_dir(root).unwrap();
        }
    }
    let capture = env::var("WIND_CAPTURE").ok();
    let profile = env::var("WIND_PROFILE")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|frames| *frames > 0);
    let hidden = capture.is_some()
        || env::var_os("WIND_HIDDEN").is_some()
        || (profile.is_some() && !cfg!(feature = "gizlet-os"));
    let mut flags = if hidden {
        Flag::FLAG_WINDOW_HIDDEN as u32
    } else {
        Flag::FLAG_VSYNC_HINT as u32
    };
    if !hidden && !cfg!(any(feature = "gizlet-os", target_os = "emscripten")) {
        flags |= Flag::FLAG_WINDOW_RESIZABLE as u32 | Flag::FLAG_WINDOW_HIGHDPI as u32;
    }
    unsafe {
        #[cfg(target_os = "macos")]
        if hidden {
            glfwInitHint(0x0005_1002, 0);
        }
        ray::SetConfigFlags(flags);
        ray::SetTraceLogLevel(ray::TraceLogLevel::LOG_WARNING as i32);
        let (width, height) = if cfg!(feature = "gizlet-os") {
            (0, 0)
        } else {
            env::var("WIND_SIZE")
                .ok()
                .and_then(|size| {
                    let (width, height) = size.split_once('x')?;
                    Some((width.parse().ok()?, height.parse().ok()?))
                })
                .unwrap_or((1024, 768))
        };
        ray::InitWindow(width, height, c"Windbell Isle  ·  风铃屿".as_ptr());
        assert!(ray::IsWindowReady());
        ray::SetExitKey(0);
        ray::SetTargetFPS(if hidden || cfg!(target_arch = "wasm32") {
            0
        } else {
            60
        });
        #[cfg(not(target_os = "emscripten"))]
        let mut buffers = Box::new(ray::rlLoadRenderBatch(24, 4096));
        #[cfg(not(target_os = "emscripten"))]
        ray::rlSetRenderBatchActive(buffers.as_mut());
        let app = App::new(hidden || profile.is_some());
        #[cfg(target_os = "emscripten")]
        emscripten_set_main_loop_arg(animation, Box::into_raw(Box::new(app)).cast(), 0, 1);
        #[cfg(not(target_os = "emscripten"))]
        {
            let mut app = app;
            if let Some(frames) = profile {
                profile_game(&mut app, frames);
            } else if let Some(dir) = capture {
                if env::var_os("WIND_REEL").is_some() {
                    capture_motion(&mut app, PathBuf::from(dir));
                } else {
                    capture_game(&mut app, PathBuf::from(dir));
                }
            } else {
                while !ray::WindowShouldClose() && !app.game.quit {
                    app.tick();
                    app.draw(None);
                }
            }
            drop(app);
            ray::rlSetRenderBatchActive(std::ptr::null_mut());
            ray::rlUnloadRenderBatch(*buffers);
            ray::CloseWindow();
        }
    }
}

fn main() {
    start();
}

#[cfg(not(target_os = "emscripten"))]
fn capture_motion(app: &mut App, folder: PathBuf) {
    use glam::vec3;
    use std::f32::consts::PI;
    std::fs::create_dir_all(&folder).unwrap();
    app.input.keyboard = false;
    app.game.begin();
    let duration = env::var("WIND_FRAMES")
        .ok()
        .and_then(|name| name.parse().ok())
        .unwrap_or(360);
    for frame in 0..duration {
        let game = &mut app.game;
        let mut input = Keys::default();
        match frame {
            37 => {
                game.page = 2;
            }
            84 => {
                game.screen = Screen::Play;
                game.save.taught = true;
                game.pos = vec3(0., 3., 50.);
                game.facing = PI;
                game.yaw = 0.;
                game.pitch = 0.06;
                game.bottle = Some(0);
            }
            202 => {
                game.bottle = None;
                game.pos = vec3(0., land(vec2(0., 26.)), 26.);
                game.facing = 0.;
                game.yaw = 0.;
                game.pitch = 0.19;
            }
            290 => {
                game.pos = vec3(-14., 10.2, -45.);
                game.yaw = 0.;
                game.pitch = 0.26;
                game.facing = 0.;
                game.grounded = true;
                game.velocity = 0.;
                game.bottle = Some(3);
            }
            _ => (),
        }
        if (202..360).contains(&frame) {
            input.walk = vec2(0., 1.);
        }
        if (202..290).contains(&frame) {
            input.jump = frame == 242;
        }
        if frame >= 290 {
            input.jump = frame == 304 || frame == 333;
            input.wind = frame == 330;
        }
        for substep in 0..2 {
            game.update(
                if substep == 0 {
                    input
                } else {
                    Keys {
                        walk: input.walk,
                        ..Keys::default()
                    }
                },
                1. / 60.,
            );
        }
        let path = folder.join(format!("{frame:04}.rgba"));
        app.draw(path.to_str());
    }
}

#[cfg(not(target_os = "emscripten"))]
fn capture_game(app: &mut App, folder: PathBuf) {
    use glam::vec3;
    use std::f32::consts::FRAC_PI_2;
    std::fs::create_dir_all(&folder).unwrap();
    app.input.keyboard = false;
    for name in [
        "title", "portrait", "story", "minnow", "friend", "harbor", "mill", "falls", "tide",
        "pass", "tower", "pause", "chord", "end", "sunset",
    ] {
        let game = &mut app.game;
        game.time = 1.84;
        game.clock = 2.5;
        game.save.taught = true;
        game.screen = Screen::Play;
        game.save.safe = 0;
        game.restore();
        match name {
            "title" => game.screen = Screen::Title,
            "portrait" => {
                game.pos = vec3(-21., land(vec2(-21., 13.)), 13.);
                game.pitch = 0.015;
                game.yaw = 0.22;
            }
            "story" | "friend" | "minnow" => {
                game.begin();
                if name == "minnow" {
                    game.page = 1;
                }
                if name == "friend" {
                    game.page = 2;
                }
            }
            "mill" => {
                game.pos = vec3(-44.1, 3., 0.28);
                game.chosen = 0;
                game.swing = 0.;
                game.bottle = Some(1);
                game.yaw = -FRAC_PI_2;
                game.pitch = -0.075;
            }
            "falls" => {
                game.pos = vec3(-14., 11.35, -55.);
                game.chosen = 1;
                game.grounded = false;
                game.glide = true;
                game.pitch = 0.29;
                game.stamina = 4.25;
            }
            "tide" => {
                game.pos = vec3(48.3, 3., 8.);
                game.yaw = FRAC_PI_2;
                game.pitch = 0.32;
                game.bottle = Some(4);
                game.chosen = 2;
                game.time = 8.;
            }
            "pass" => {
                game.pos = SAFE[6];
                game.pitch = -0.18;
                game.save.order = vec![0, 1, 2];
                game.chosen = 3;
            }
            "tower" => {
                game.pos = vec3(6., 22., 4.);
                game.yaw = 2.88;
                game.pitch = 0.55;
                game.glide = true;
                game.grounded = false;
                game.chosen = 3;
            }
            "pause" => {
                game.screen = Screen::Pause;
                game.chosen = 2;
            }
            "chord" | "end" | "sunset" => {
                game.screen = Screen::Finale;
                game.story = Story::Ending;
                game.page = usize::from(name != "chord");
                game.sunset = if name == "chord" { 0.44 } else { 1. };
                if name == "sunset" {
                    game.save.kite = 2;
                    game.page = 2;
                }
            }
            _ => {
                game.save.taught = false;
                game.pitch = 0.03;
            }
        }
        game.facing = if name == "portrait" {
            std::f32::consts::PI + 0.06
        } else {
            game.yaw
        };
        app.view.settle(game);
        let path = folder.join(format!("{name}.png"));
        let stats = app.draw(path.to_str());
        println!("{name} {stats:?}");
    }
}

#[cfg(not(target_os = "emscripten"))]
fn profile_game(app: &mut App, frames: usize) {
    use glam::vec3;
    use std::time::Instant;
    const WARM: usize = 30;
    let mut exceeded = false;
    for (station, anchor) in [
        ("pier", SAFE[0]),
        ("mill", SAFE[2]),
        ("falls", vec3(-14., 11., -56.)),
        ("tide", vec3(49., 3., 8.)),
        ("tower", vec3(5., 22., 2.)),
        ("pass", SAFE[6]),
        ("sweep", SAFE[1]),
        ("pause", SAFE[6]),
    ] {
        let mut peak = Stats::default();
        let mut worst = 0.0_f64;
        let mut sum = 0.;
        let mut times = Vec::with_capacity(frames);
        app.game.screen = Screen::Play;
        app.game.save.order = vec![1, 0, 2];
        app.game.save.taught = true;
        app.game.save.bridge = true;
        app.game.restore();
        for index in 0..(frames + WARM) {
            let started = Instant::now();
            let angle = index as f32 * std::f32::consts::TAU / 180.;
            let game = &mut app.game;
            let _keys = app.input.read(unsafe { ray::GetTime() });
            game.update(Keys::default(), 1. / 60.);
            game.pos = if station == "sweep" {
                let distance = 34. + 6. * (angle * 2.).sin();
                vec3(distance * angle.cos(), 6., distance * angle.sin())
            } else {
                anchor
            };
            game.screen = if station == "pause" && index >= WARM {
                Screen::Pause
            } else {
                Screen::Play
            };
            game.glide = matches!(station, "tower" | "falls" | "sweep");
            game.pulse = 0.4;
            game.velocity = 0.;
            game.grounded = !game.glide;
            game.yaw = angle;
            game.facing = angle;
            game.pitch = 0.32 + angle.sin() * 0.24;
            let stats = app.draw(None);
            let elapsed = started.elapsed().as_secs_f64() * 1000.;
            if index >= WARM {
                if station == "pause" && index < WARM + 18 {
                    println!("pause +{} {stats:?} {elapsed:.3} ms", index - WARM);
                }
                peak.calls = peak.calls.max(stats.calls);
                peak.tris = peak.tris.max(stats.tris);
                peak.vertices = peak.vertices.max(stats.vertices);
                times.push(elapsed);
                sum += elapsed;
                worst = worst.max(elapsed);
                exceeded |= stats.tris > 18000
                    || stats.calls > 30
                    || stats.vertices > if station == "pause" { 1760 } else { 480 };
            }
        }
        times.sort_by(f64::total_cmp);
        let average = sum / frames as f64;
        println!(
            "{station} peak={peak:?} avg={average:.3} p95={:.3} worst={worst:.3} ms",
            times[frames * 95 / 100]
        );
        if cfg!(feature = "gizlet-os") {
            exceeded |= average > 16.8 || worst > 18.;
        }
    }
    assert!(!exceeded, "Rendering budget exceeded");
}
