use crate::{
    game::{Game, Keys, Save, Screen, Story},
    render::Stats,
    saves::Writer,
    world::{BELLS, SAFE},
    App, Music,
};
use glam::{vec3, Vec3};
use std::{
    env, fs,
    io::{BufWriter, Write},
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const WARM: usize = 30;
const TRIGGER: usize = 18;

struct Sample {
    stats: Stats,
    work: f64,
    total: f64,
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
        if frame < TRIGGER
            && matches!(
                name,
                "gust" | "sweep" | "third" | "save" | "pause" | "resume"
            )
        {
            println!("{name} +{frame} {stats:?} work={cpu:.3} total={total:.3} ms");
        }
    }
    let count = times.len();
    let average = times.iter().sum::<f64>() / count as f64;
    times.sort_by(f64::total_cmp);
    let worst = times[count - 1];
    let p95 = times[count * 95 / 100];
    let mean_work = work / count as f64;
    println!("{name} peak={peak:?} frames={count} work={mean_work:.3} avg={average:.3} p95={p95:.3} worst={worst:.3} ms over18={late}");
    let geometry = if name == "pause" {
        peak.tris == 0 && peak.calls == 0 && peak.vertices <= 1760
    } else {
        peak.tris <= 18000 && peak.calls <= 30 && peak.vertices <= 480
    };
    geometry && (!cfg!(feature = "gizlet-os") || (average <= 16.8 && worst <= 18.))
}

fn place(game: &mut Game, pos: Vec3, angle: f32, glide: bool) {
    game.pos = pos;
    game.glide = glide;
    game.pulse = 0.4;
    game.velocity = 0.;
    game.grounded = !glide;
    game.yaw = angle;
    game.facing = angle;
    game.pitch = 0.32 + angle.sin() * 0.24;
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
        app.music = Some(Music::new());
    }
    let mut passed = true;
    let mut busiest = (0, SAFE[6], 0., false);
    for (station, anchor) in [
        ("gust", SAFE[0]),
        ("third", BELLS[2] - Vec3::X * 2.),
        ("save", SAFE[1] + Vec3::Z * 3.),
        ("pier", SAFE[0]),
        ("mill", SAFE[2]),
        ("falls", vec3(-14., 11., -56.)),
        ("tide", vec3(49., 3., 8.)),
        ("tower", vec3(5., 22., 2.)),
        ("pass", SAFE[6]),
        ("sweep", SAFE[1]),
        ("pause", SAFE[6]),
    ] {
        let event = matches!(station, "gust" | "third" | "save");
        let pause = station == "pause";
        let count = if event {
            frames.clamp(TRIGGER, 180)
        } else if pause {
            frames.max(TRIGGER)
        } else {
            frames
        };
        let resume = if pause { TRIGGER * 2 } else { 0 };
        let mut samples = Vec::with_capacity(count + resume);
        let save = Save {
            begun: true,
            taught: station != "gust",
            bridge: !matches!(station, "gust" | "save"),
            order: match station {
                "gust" | "save" => Vec::new(),
                "third" => vec![1, 0],
                _ => vec![1, 0, 2],
            },
            ..Save::default()
        };
        app.game = Game::new(save, app.game.zh);
        app.game.screen = Screen::Play;
        app.game.pos = anchor;
        if pause {
            place(&mut app.game, busiest.1, busiest.2, busiest.3);
        }
        app.view.settle(&mut app.game);
        let path = folder.join(station);
        app.saves = Writer::open_in(path.clone(), false).0;
        for index in 0..(WARM + count + resume) {
            let started = Instant::now();
            let _input = app.input.read(unsafe { raylib_sys::GetTime() });
            let trigger = index == WARM;
            let keys = Keys {
                wind: station == "gust" && (index == WARM - 4 || trigger),
                start: pause && (trigger || index == WARM + count),
                ..Keys::default()
            };
            if trigger && station == "third" {
                assert_eq!(app.game.save.order, [1, 0]);
                app.game.pos = BELLS[2];
            } else if trigger && station == "save" {
                assert_eq!(app.game.save.safe, 0);
                app.game.pos = SAFE[1];
            } else if trigger && station == "gust" {
                assert!(!app.game.save.taught && app.game.bottle == Some(0));
            }
            app.advance(keys, 1. / 60.);
            if pause {
                place(&mut app.game, busiest.1, busiest.2, busiest.3);
            } else if !event {
                let step = if station == "sweep" {
                    index.saturating_sub(WARM - 1)
                } else {
                    index
                };
                let angle = step as f32 * std::f32::consts::TAU / 180.;
                let pos = if station == "sweep" {
                    let distance = 34. + 6. * (angle * 2.).sin();
                    vec3(distance * angle.cos(), 6., distance * angle.sin())
                } else {
                    anchor
                };
                place(
                    &mut app.game,
                    pos,
                    angle,
                    matches!(station, "tower" | "falls" | "sweep"),
                );
            }
            let mut work = 0.;
            let stats = app.draw_frame(None, || work = started.elapsed().as_secs_f64() * 1000.);
            let total = started.elapsed().as_secs_f64() * 1000.;
            if index < WARM {
                continue;
            }
            if pause {
                assert_eq!(app.game.screen == Screen::Pause, index < WARM + count);
            } else if !event && stats.tris > busiest.0 {
                busiest = (stats.tris, app.game.pos, app.game.yaw, app.game.glide);
            }
            if trigger {
                match station {
                    "gust" => assert!(app.game.save.taught && app.game.story == Story::Hope),
                    "third" => assert!(app.game.all() && app.game.story == Story::Rung(2)),
                    "save" => assert_eq!(app.game.save.safe, 1),
                    _ => (),
                }
            }
            samples.push(Sample { stats, work, total });
        }
        app.saves = Writer::open(true).0;
        if event || pause {
            let saved: Save =
                serde_json::from_slice(&fs::read(path.join("voyage.json")).unwrap()).unwrap();
            assert!(saved.valid());
            assert_eq!(saved, app.game.save);
        }
        passed &= record(station, &samples[..count], &mut trace);
        if pause {
            passed &= record("resume", &samples[count..], &mut trace);
        }
        trace.flush().unwrap();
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
}
