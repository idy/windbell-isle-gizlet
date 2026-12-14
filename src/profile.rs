use crate::{
    game::{Game, Keys, Save, Screen, Story},
    render::Stats,
    saves::Writer,
    world::{angle_diff, BELLS, SAFE, VENT},
    App, Music,
};
use glam::{vec3, Vec2, Vec3};
use std::{
    env,
    f32::consts::{FRAC_PI_2, TAU},
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const WARM: usize = 30;
const TRIGGER: usize = 18;
const STEP: f32 = 1. / 60.;
const HANDHELD: bool = cfg!(all(feature = "gizlet-os", target_arch = "aarch64"));
const STATIONS: [&str; 14] = [
    "gust",
    "third",
    "save",
    "pier",
    "mill",
    "mill_unlocked",
    "falls",
    "tide",
    "tide_mixed",
    "tower",
    "pass",
    "sweep",
    "pan",
    "pause",
];

struct Sample {
    stats: Stats,
    work: f64,
    total: f64,
}

fn heaviest(samples: &[Sample]) -> (usize, f64) {
    let width = TRIGGER.min(samples.len());
    let mut ranks = [(0, 0.); TRIGGER];
    samples
        .windows(width)
        .enumerate()
        .map(|(start, window)| {
            for (offset, sample) in window.iter().enumerate() {
                let overtime = (sample.total - 1000. / 60.).max(0.);
                ranks[offset] = (start + offset, sample.work + overtime);
            }
            let median = (width - 1) / 2;
            ranks[..width].select_nth_unstable_by(median, |left, right| left.1.total_cmp(&right.1));
            ranks[median]
        })
        .max_by(|left, right| left.1.total_cmp(&right.1))
        .unwrap()
}

fn sample_series(count: usize, min_ms: f64, mut next: impl FnMut(usize) -> Sample) -> Vec<Sample> {
    let mut samples = Vec::with_capacity(count + 600);
    let mut elapsed = 0.;
    while samples.len() < count || elapsed < min_ms {
        let sample = next(samples.len());
        elapsed += sample.total;
        samples.push(sample);
    }
    samples
}

fn steady_ms(count: usize, handheld: bool) -> f64 {
    if handheld && count >= 3600 {
        60_000.
    } else {
        0.
    }
}

fn output_folder() -> PathBuf {
    let root = env::var_os("WIND_PROFILE_DIR")
        .or_else(|| env::var_os("GIZLET_SAVE_DIR"))
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    fs::create_dir_all(&root).unwrap();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let folder = root.join(format!("wind-profile-{stamp}-{}", std::process::id()));
    fs::create_dir(&folder).unwrap();
    folder
}

fn record(name: &str, samples: &[Sample], trace: &mut impl Write) -> bool {
    let mut peak = Stats::default();
    let mut work = 0.;
    let mut elapsed = 0.;
    let mut times = Vec::with_capacity(samples.len());
    let mut late = 0;
    for (frame, sample) in samples.iter().enumerate() {
        let Sample {
            stats,
            work: cpu,
            total,
        } = *sample;
        peak.calls = peak.calls.max(stats.calls);
        peak.tris = peak.tris.max(stats.tris);
        peak.vertices = peak.vertices.max(stats.vertices);
        times.push(total);
        work += cpu;
        late += usize::from(total > 18.);
        writeln!(
            trace,
            "{name},{frame},{},{},{},{cpu:.6},{total:.6}",
            stats.tris, stats.calls, stats.vertices
        )
        .unwrap();
        if (frame < TRIGGER || (HANDHELD && elapsed < 300.))
            && matches!(
                name,
                "gust"
                    | "sweep"
                    | "third"
                    | "updraft"
                    | "pan"
                    | "tide_mixed"
                    | "save"
                    | "pause"
                    | "resume"
            )
        {
            println!("{name} +{frame} {stats:?} work={cpu:.3} total={total:.3} ms");
        }
        elapsed += total;
    }
    let count = times.len();
    let average = elapsed / count as f64;
    times.sort_by(f64::total_cmp);
    let worst = times[count - 1];
    let p95 = times[count * 95 / 100];
    let mean_work = work / count as f64;
    println!("{name} peak={peak:?} frames={count} work={mean_work:.3} avg={average:.3} p95={p95:.3} worst={worst:.3} ms over18={late} elapsed_ms={elapsed:.3}");
    let geometry = if name == "pause" {
        peak.tris == 0 && peak.calls == 0 && peak.vertices <= 1760
    } else {
        peak.tris <= 18000 && peak.calls <= 30 && peak.vertices <= 480
    };
    geometry && (!cfg!(feature = "gizlet-os") || (average <= 16.8 && worst <= 18.))
}

fn anchor(name: &str) -> Vec3 {
    match name {
        "gust" | "pier" => SAFE[0],
        "third" => BELLS[2] - Vec3::X * 1.64,
        "save" => SAFE[1] + Vec3::Z * 2.39,
        "mill" | "mill_unlocked" => SAFE[2],
        "falls" => vec3(-14., 11., -56.),
        "tide" => vec3(49., 3., 8.),
        "tide_mixed" => vec3(49.7, 3., 8.),
        "tower" => vec3(5., 22., 2.),
        "pass" => SAFE[6],
        "pan" | "sweep" => SAFE[1],
        _ => unreachable!(),
    }
}

fn setup(name: &str, zh: bool) -> Game {
    let save = Save {
        begun: true,
        taught: name != "gust",
        bridge: !matches!(name, "gust" | "save" | "mill_unlocked"),
        order: match name {
            "gust" | "save" => Vec::new(),
            "third" => vec![1, 0],
            "mill_unlocked" => vec![1, 2],
            _ => vec![1, 0, 2],
        },
        ..Save::default()
    };
    assert!(save.valid());
    let mut game = Game::new(save, zh);
    game.screen = Screen::Play;
    game.pos = anchor(name);
    game.yaw = match name {
        "mill_unlocked" => -FRAC_PI_2,
        "tide_mixed" | "third" => FRAC_PI_2,
        _ => 0.,
    };
    game.pitch = 0.32;
    game.facing = game.yaw;
    game
}

fn controls(game: &Game, name: &str, index: usize) -> Keys {
    let trigger = index == WARM;
    let mut keys = Keys::default();
    match name {
        "gust" => keys.wind = index == WARM - 4 || trigger,
        "third" | "save" if trigger => keys.walk = Vec2::Y,
        "pan" if index >= WARM => keys.look = Vec2::X,
        "tide_mixed" if index >= WARM => keys.shove = game.flip[0] <= STEP,
        _ => (),
    }
    keys
}

fn place(game: &mut Game, name: &str, index: usize) {
    let step = if name == "sweep" {
        index.saturating_sub(WARM - 1)
    } else {
        index
    };
    let angle = step as f32 * TAU / 180.;
    game.pos = match name {
        "sweep" => {
            let distance = 34. + 6. * (angle * 2.).sin();
            vec3(distance * angle.cos(), 6., distance * angle.sin())
        }
        "tower" | "falls" | "pier" | "mill" | "tide" | "pass" => anchor(name),
        _ => return,
    };
    game.glide = matches!(name, "tower" | "falls" | "sweep");
    game.pulse = 0.4;
    game.velocity = 0.;
    game.grounded = !game.glide;
    game.yaw = angle;
    game.facing = angle;
    game.pitch = 0.32 + angle.sin() * 0.24;
}

fn measure(app: &mut App, keys: Keys, name: &str, index: usize) -> Sample {
    let started = Instant::now();
    let _input = app.input.read(unsafe { raylib_sys::GetTime() });
    app.advance(keys, STEP);
    place(&mut app.game, name, index);
    let mut work = 0.;
    let stats = app.draw_frame(None, || work = started.elapsed().as_secs_f64() * 1000.);
    Sample {
        stats,
        work,
        total: started.elapsed().as_secs_f64() * 1000.,
    }
}

fn check_trigger(game: &Game, name: &str) {
    match name {
        "gust" => {
            assert!(game.save.taught && game.screen == Screen::Talk && game.story == Story::Hope)
        }
        "third" => {
            assert_eq!(game.save.order, [1, 0, 2]);
            assert_eq!(game.save.safe, 5);
            assert!(game.screen == Screen::Talk && game.story == Story::Rung(2));
        }
        "save" => assert_eq!(game.save.safe, 1),
        _ => (),
    }
}

fn check_scene(game: &Game, name: &str, yaw: f32, swing: f32) {
    assert_eq!(game.screen, Screen::Play, "{name}");
    match name {
        "mill_unlocked" => assert!(
            !game.save.bridge && game.bottle.is_none() && game.still <= 0. && game.swing != swing
        ),
        "tide_mixed" => assert!(game.flip[0] > 0. && game.flip[1..] == [0., 0.]),
        "pan" => assert!(angle_diff(game.yaw - yaw) > TAU / 180. && game.pos == SAFE[1]),
        _ => (),
    }
}

fn return_keys(game: &Game, index: usize) -> Keys {
    let mut keys = Keys::default();
    if game.screen == Screen::Talk {
        keys.jump = index.is_multiple_of(3);
    } else if game.ride.is_none() {
        if game.near_bell == Some(2) {
            keys.shove = true;
        } else if game.bottle.is_none() {
            assert_eq!(game.pos, SAFE[6]);
            keys.wind = true;
        } else {
            keys.walk = Vec2::Y;
            keys.jump = game.pos.z <= VENT.z + 1.;
            keys.hold = keys.jump;
        }
    }
    keys
}

fn ascend(app: &mut App, samples: &mut Vec<Sample>) -> usize {
    let mut rode = false;
    for index in 0..360 {
        let keys = return_keys(&app.game, index);
        samples.push(measure(app, keys, "return", index));
        rode |= app.game.ride.is_some();
        if app.game.rise {
            assert!(keys.jump && app.game.glide && app.game.bottle == Some(5));
            break;
        }
    }
    assert!(rode && app.game.rise && app.game.save.safe == 6);
    let launch = samples.len() - 1;
    while app.game.rise {
        assert!(samples.len() - launch < 240, "updraft never finished");
        samples.push(measure(
            app,
            Keys::default(),
            "updraft",
            samples.len() - launch,
        ));
    }
    assert!(app.game.glide && app.game.pos.y > 23. && samples.len() - launch >= TRIGGER);
    launch
}

fn check_save(path: &Path, expected: &Save) {
    let saved: Save = serde_json::from_slice(&fs::read(path.join("voyage.json")).unwrap()).unwrap();
    assert!(saved.valid());
    assert_eq!(&saved, expected);
}

pub fn run(app: &mut App, frames: usize) {
    let folder = output_folder();
    println!("Windbell profile: {}", folder.display());
    let mut trace = BufWriter::new(fs::File::create(folder.join("frames.csv")).unwrap());
    writeln!(
        trace,
        "scene,frame,triangles,draws,vertices,work_ms,frame_ms"
    )
    .unwrap();
    if cfg!(feature = "gizlet-os") || env::var_os("WIND_PROFILE_AUDIO").is_some() {
        let music = Music::new();
        let started = Instant::now();
        while music.mixed_frames() == 0 && started.elapsed().as_secs_f32() < 5. {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(music.mixed_frames() > 0, "No audio callback during warm-up");
        app.music = Some(music);
    }
    let initial_audio = app.music.as_ref().map(Music::mixed_frames);
    let mut passed = true;
    let mut busiest = ("", 0usize, -1., Stats::default());
    for station in STATIONS {
        let event = matches!(station, "gust" | "third" | "save");
        let pause = station == "pause";
        let (name, replay) = if pause {
            let (source, frame, score, stats) = busiest;
            println!("Pause source {source} frame={frame} median_load_ms={score:.3} {stats:?}");
            (source, frame + 1)
        } else {
            (station, 0)
        };
        let offset = replay.saturating_sub(TRIGGER);
        app.game = setup(name, app.game.zh);
        for index in 0..offset {
            let keys = controls(&app.game, name, index);
            app.game.update(keys, STEP);
            place(&mut app.game, name, index);
        }
        app.game.dirty = false;
        app.view.settle(&mut app.game);
        let path = folder.join(station);
        let writer = Writer::open_in(path.clone(), false).0;
        let ascent_path = folder.join("updraft");
        let ascent_writer =
            (station == "third").then(|| Writer::open_in(ascent_path.clone(), false).0);
        let mut lead = Vec::with_capacity(TRIGGER);
        for index in offset..replay + WARM {
            let keys = controls(&app.game, name, index);
            let sample = measure(app, keys, name, index);
            if index >= offset + WARM {
                lead.push(sample);
            }
        }
        assert_eq!(app.game.screen, Screen::Play);
        match station {
            "gust" => assert!(!app.game.save.taught && app.game.bottle == Some(0)),
            "third" => assert_eq!(app.game.save.order, [1, 0]),
            "save" => assert_eq!(app.game.save.safe, 0),
            "tide_mixed" => assert_eq!(app.game.flip, [0.; 3]),
            _ => (),
        }
        let count = if event {
            frames.clamp(TRIGGER, 180)
        } else if matches!(station, "pause" | "pan" | "tide_mixed" | "mill_unlocked") {
            frames.max(TRIGGER)
        } else {
            frames
        };
        app.saves = writer;
        let mut samples = sample_series(count, steady_ms(count, HANDHELD), |frame| {
            let index = WARM + frame;
            let mut keys = controls(&app.game, station, index);
            keys.start = pause && frame == 0;
            let (yaw, swing) = (app.game.yaw, app.game.swing);
            let sample = measure(app, keys, station, index);
            if frame == 0 {
                check_trigger(&app.game, station);
            }
            if pause {
                assert_eq!(app.game.screen, Screen::Pause);
            } else if !event {
                check_scene(&app.game, station, yaw, swing);
            }
            sample
        });
        let measured = samples.len();
        if let Some(writer) = ascent_writer {
            let bell_save = app.game.save.clone();
            let bell_writer = std::mem::replace(&mut app.saves, writer);
            let launch = ascend(app, &mut samples);
            passed &= record("third", &samples[..measured], &mut trace);
            passed &= record("return", &samples[measured..launch], &mut trace);
            passed &= record("updraft", &samples[launch..], &mut trace);
            drop(bell_writer);
            check_save(&path, &bell_save);
        } else if pause {
            for frame in 0..TRIGGER * 2 {
                let index = replay + WARM - 1 + frame;
                let keys = if frame == 0 {
                    Keys {
                        start: true,
                        ..Keys::default()
                    }
                } else {
                    controls(&app.game, name, index)
                };
                samples.push(measure(app, keys, name, index));
                assert_eq!(app.game.screen, Screen::Play);
            }
            println!(
                "Pause replay {} frame={} {:?}",
                name,
                replay - 1,
                lead.last().unwrap().stats
            );
            passed &= record("pause_lead", &lead, &mut trace);
            passed &= record("pause", &samples[..measured], &mut trace);
            passed &= record("resume", &samples[measured..], &mut trace);
        } else {
            if !event {
                let (frame, score) = heaviest(&samples);
                if score > busiest.2 {
                    busiest = (station, frame, score, samples[frame].stats);
                }
            }
            passed &= record(station, &samples, &mut trace);
        }
        trace.flush().unwrap();
        app.saves = Writer::open(true).0;
        if station == "third" {
            check_save(&ascent_path, &app.game.save);
        } else if event || pause {
            check_save(&path, &app.game.save);
        }
    }
    if let (Some(music), Some(start)) = (&app.music, initial_audio) {
        let mixed = music.mixed_frames().wrapping_sub(start);
        println!("Audio frames mixed during measurement: {mixed}");
        assert!(mixed > 0, "Audio callback stopped after warm-up");
    }
    assert!(passed, "Rendering budget exceeded");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn within_budget(scene: &str, tris: usize, calls: usize, vertices: usize) -> bool {
        let stats = Stats {
            tris,
            calls,
            vertices,
        };
        let sample = Sample {
            stats,
            work: 2.,
            total: 16.,
        };
        let mut trace = Vec::new();
        let passed = record(scene, &[sample], &mut trace);
        let row = String::from_utf8(trace).unwrap();
        assert_eq!(
            row,
            format!("{scene},0,{tris},{calls},{vertices},2.000000,16.000000\n")
        );
        passed
    }

    #[test]
    fn active_frames_obey_all_three_limits() {
        assert!(within_budget("sweep", 18000, 30, 480));
        assert!(!within_budget("third", 18001, 30, 480));
        assert!(!within_budget("gust", 18000, 31, 480));
        assert!(!within_budget("resume", 18000, 30, 484));
    }

    #[test]
    fn pause_has_a_separate_overlay_budget_and_no_3d_pass() {
        assert!(within_budget("pause", 0, 0, 1760));
        assert!(!within_budget("pause", 0, 0, 1764));
        assert!(!within_budget("pause", 1, 1, 4));
    }

    #[test]
    fn device_run_extends_only_full_windows() {
        for (count, device, total, expected) in [
            (3600, true, 15., 4000),
            (3600, true, 17., 3600),
            (3600, false, 1., 3600),
            (24, true, 1., 24),
        ] {
            let samples = sample_series(count, steady_ms(count, device), |_| Sample {
                stats: Stats::default(),
                work: 1.,
                total,
            });
            assert_eq!(samples.len(), expected);
        }
    }

    #[test]
    fn pause_load_ignores_an_isolated_stall() {
        let mut samples = sample_series(54, 0., |index| Sample {
            stats: Stats::default(),
            work: if (18..36).contains(&index) { 9. } else { 4. },
            total: 16.7,
        });
        samples[0].work = 90.;
        samples[0].total = 100.;
        assert!((18..36).contains(&heaviest(&samples).0));
        for sample in &mut samples[36..] {
            sample.total = 25.;
        }
        assert!(heaviest(&samples).0 >= 36);
        assert_eq!(heaviest(&samples[..1]).0, 0);
    }

    #[test]
    fn scripted_triggers_and_steady_views_reach_the_expected_states() {
        for name in STATIONS.into_iter().filter(|name| *name != "pause") {
            let mut game = setup(name, true);
            let event = matches!(name, "gust" | "third" | "save");
            let count = if event { 180 } else { 3600 };
            for index in 0..WARM + count {
                let (yaw, swing) = (game.yaw, game.swing);
                let keys = controls(&game, name, index);
                game.update(keys, STEP);
                place(&mut game, name, index);
                assert!(game.save.valid());
                if index < WARM {
                    assert_eq!(game.screen, Screen::Play);
                    continue;
                }
                if index == WARM {
                    check_trigger(&game, name);
                }
                if !event {
                    check_scene(&game, name, yaw, swing);
                }
            }
            if !event {
                let state = (game.pos, game.yaw, game.swing, game.flip, game.time);
                let start = Keys {
                    start: true,
                    ..Keys::default()
                };
                game.dirty = false;
                game.update(start, STEP);
                assert!(game.dirty && game.screen == Screen::Pause);
                for _ in 0..TRIGGER {
                    game.update(Keys::default(), STEP);
                }
                game.update(start, STEP);
                assert_eq!(game.screen, Screen::Play);
                assert_eq!(
                    (game.pos, game.yaw, game.swing, game.flip, game.time),
                    state
                );
            }
            if name == "third" {
                let mut rode = false;
                let mut rose = false;
                for index in 0..600 {
                    let keys = if rose {
                        Keys::default()
                    } else {
                        return_keys(&game, index)
                    };
                    game.update(keys, STEP);
                    rode |= game.ride.is_some();
                    rose |= game.rise;
                    if rose && !game.rise {
                        break;
                    }
                }
                assert!(rode && rose && !game.rise && game.glide && game.pos.y > 23.);
                assert_eq!((game.save.safe, game.bottle), (6, Some(5)));
            }
        }
    }
}
