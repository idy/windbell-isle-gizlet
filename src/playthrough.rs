use crate::{
    audio::Cue,
    game::{Game, Keys, Screen, Story, Target},
    world::{Tile, SAFE, VENT},
};
use glam::Vec2;

const UP: Vec2 = Vec2::Y;
const DOWN: Vec2 = Vec2::NEG_Y;
const RIGHT: Vec2 = Vec2::X;
const LEFT: Vec2 = Vec2::NEG_X;

fn walk(direction: Vec2) -> Keys {
    Keys {
        walk: direction,
        ..Keys::default()
    }
}

fn jump(direction: Vec2) -> Keys {
    Keys {
        jump: true,
        hold: true,
        ..walk(direction)
    }
}

fn frame(game: &mut Game, keys: Keys) {
    game.update(keys, 1. / 60.);
    assert!(
        game.save.valid(),
        "invalid save at {:?}: {:?}",
        game.pos,
        game.save
    );
}

fn wait(game: &mut Game, frames: usize) {
    for _ in 0..frames {
        frame(game, Keys::default());
    }
}

fn platform_active(game: &Game, kind: Tile) -> bool {
    game.tiles
        .iter()
        .any(|tile| tile.kind == kind && game.active(tile))
}

#[track_caller]
fn until(game: &mut Game, keys: Keys, done: impl Fn(&Game) -> bool) {
    for _ in 0..1200 {
        if done(game) {
            return;
        }
        if game.screen != Screen::Play || game.cue == Some(Cue::Splash) {
            break;
        }
        frame(game, keys);
    }
    panic!(
        "stopped at {:?}, yaw {}, {:?}, cue {:?}, bottle {:?}, stamina {}, save {:?}",
        game.pos, game.yaw, game.screen, game.cue, game.bottle, game.stamina, game.save
    );
}

fn wind(game: &mut Game, target: Target) {
    assert_eq!(
        game.target(),
        target,
        "at {:?}, facing {}",
        game.pos,
        game.facing
    );
    frame(
        game,
        Keys {
            wind: true,
            ..Keys::default()
        },
    );
}

fn fold(game: &mut Game) {
    assert!(game.glide);
    frame(
        game,
        Keys {
            cancel: true,
            ..Keys::default()
        },
    );
    assert!(!game.glide);
}

fn dialogue(game: &mut Game, story: Story) {
    assert_eq!(game.story, story);
    let screen = if story == Story::Ending {
        Screen::Finale
    } else {
        Screen::Talk
    };
    for page in 0..game.lines().len() {
        assert_eq!((game.screen, game.page), (screen, page));
        wait(game, 1);
        frame(game, jump(Vec2::ZERO));
    }
}

fn new_journey() -> Game {
    let mut game = pier();
    wind(&mut game, Target::Wheel(0));
    wait(&mut game, 1);
    wind(&mut game, Target::Kite);
    dialogue(&mut game, Story::Hope);
    assert!(game.save.taught);
    assert!(game.clock < 120.);
    game
}

fn pier() -> Game {
    let mut game = Game::new(Default::default(), true);
    frame(&mut game, jump(Vec2::ZERO));
    dialogue(&mut game, Story::Hello);
    game
}

fn to_pass(game: &mut Game) {
    until(game, walk(UP), |state| state.pos.z <= 12.);
    until(game, walk(RIGHT), |state| state.pos.x >= 5.);
    until(game, walk(UP), |state| state.pos.z <= 8.);
    assert_eq!(game.save.safe, 6);
}

fn to_bridge(game: &mut Game) {
    until(game, walk(LEFT), |state| state.pos.x <= -34.);
    until(game, walk(UP), |state| state.pos.z <= 0.);
    until(game, walk(LEFT), |state| state.pos.x <= -43.6);
    assert_eq!(game.save.safe, 2);
}

fn catch_bridge(game: &mut Game) {
    until(game, Keys::default(), |state| {
        state.swing.sin().abs() < 0.08
    });
    wind(game, Target::Wheel(1));
    assert_eq!(game.bridge_angle(), 0.);
    assert!(platform_active(game, Tile::Board));
}

fn mill(game: &mut Game) {
    to_bridge(game);
    catch_bridge(game);
    until(game, walk(LEFT), |state| state.pos.x <= -55.6);
    assert_eq!(game.save.safe, 3);
    wind(game, Target::Mill);
    assert!(game.save.bridge);
    until(game, walk(LEFT), |state| state.screen == Screen::Talk);
}

fn climb(game: &mut Game, direction: Vec2) {
    frame(game, jump(direction));
    let held = Keys {
        hold: true,
        ..walk(direction)
    };
    until(game, held, |state| state.climbing);
    until(game, held, |state| !state.climbing);
    assert!(game.grounded);
}

fn to_falls(game: &mut Game) {
    until(game, walk(LEFT), |state| state.pos.x <= -14.);
    until(game, walk(UP), |state| state.pos.z <= -38.5);
    assert_eq!(game.save.safe, 4);
    climb_falls(game);
}

fn climb_falls(game: &mut Game) {
    wind(game, Target::Wheel(3));
    until(game, walk(UP), |state| state.pos.z <= -40.8);
    climb(game, UP);
    until(game, walk(UP), |state| state.pos.z <= -47.8);
    wait(game, 60);
    assert_eq!(game.stamina, game.energy());
}

fn fly_to_bell(game: &mut Game) {
    wind(game, Target::Up);
    frame(game, jump(UP));
    assert!(game.glide);
    until(game, walk(UP), |state| state.pos.z <= -66.);
    fold(game);
    until(game, walk(UP), |state| state.screen == Screen::Talk);
}

fn falls(game: &mut Game) {
    to_falls(game);
    frame(game, jump(UP));
    until(game, walk(UP), |state| state.pos.y <= 9.3);
    fly_to_bell(game);
}

fn to_causeway(game: &mut Game) {
    until(game, walk(RIGHT), |state| state.pos.x >= 44.);
    assert_eq!(game.save.safe, 5);
}

fn blow_crabs(game: &mut Game, direction: Vec2) {
    wind(game, Target::Wheel(4));
    until(game, walk(direction), |state| state.pos.x >= 48.9);
    wind(game, Target::Crabs);
    assert_eq!(game.flip, [4.; 3]);
    until(game, walk(direction), |state| state.screen == Screen::Talk);
}

fn bell(game: &mut Game, index: usize) {
    match index {
        0 => mill(game),
        1 => falls(game),
        2 => {
            to_causeway(game);
            blow_crabs(game, RIGHT);
        }
        _ => unreachable!(),
    }
    assert_eq!(game.cue, Some(Cue::Bell(index)));
    assert_eq!(game.save.order.last(), Some(&index));
    dialogue(game, Story::Rung(index));
    assert_eq!(game.near_bell, Some(index));
}

fn ride(game: &mut Game) {
    frame(
        game,
        Keys {
            shove: true,
            ..Keys::default()
        },
    );
    assert!(game.ride.is_some());
    until(game, Keys::default(), |state| state.ride.is_none());
    assert_eq!(game.pos, SAFE[6]);
    assert_eq!(game.save.safe, 6);
}

fn updraft(game: &mut Game) {
    wind(game, Target::Wheel(5));
    until(game, walk(UP), |state| state.pos.z <= VENT.z + 1.);
    frame(game, jump(UP));
    assert!(game.rise);
    until(game, Keys::default(), |state| !state.rise);
    assert!(game.glide && game.pos.y > 23.);
}

fn upper_landing(game: &mut Game) {
    updraft(game);
    until(game, walk(UP), |state| state.pos.z <= -4.);
    assert_eq!(game.hint(), game.local("B  收翼", "B  Fold"));
    assert_eq!(
        game.objective().1,
        game.local("收翼，落到钟楼石台", "Fold your wing to land")
    );
    fold(game);
    until(game, Keys::default(), |state| state.grounded);
    assert_eq!(game.save.safe, 8);
}

fn ending(game: &mut Game, order: [usize; 3], pair: bool) {
    assert!(game.save.finished);
    assert_eq!(game.save.order, order);
    assert_eq!(game.cue, Some(Cue::Finale(order)));
    assert_eq!(game.save.kite == 2, pair);
    wait(game, 180);
    assert_eq!(game.sunset, 1.);
    dialogue(game, Story::Ending);
    assert_eq!(game.screen, Screen::Play);
    assert_eq!(game.pos, SAFE[1]);
}

#[test]
fn all_six_orders_at_base_stamina() {
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut game = new_journey();
        to_pass(&mut game);
        for index in order {
            bell(&mut game, index);
            ride(&mut game);
        }
        assert_eq!(game.save.order, order);
        upper_landing(&mut game);
        wind(&mut game, Target::Tower);
        assert_eq!(game.energy(), 6.);
        assert_eq!(game.save.shards, 0);
        ending(&mut game, order, false);
    }
}

fn resume(game: Game) -> Game {
    assert!(game.dirty);
    let encoded = serde_json::to_vec(&game.save).unwrap();
    let mut loaded = Game::new(serde_json::from_slice(&encoded).unwrap(), true);
    assert_eq!(loaded.save, game.save);
    frame(&mut loaded, jump(Vec2::ZERO));
    assert_eq!(loaded.screen, Screen::Play);
    assert_eq!(loaded.pos, SAFE[game.save.safe]);
    assert_eq!(loaded.stamina, loaded.energy());
    assert_eq!(loaded.bottle, None);
    assert!(!loaded.dirty);
    assert!(!loaded.glide && !loaded.climbing && !loaded.rise && loaded.ride.is_none());
    loaded
}

#[test]
fn missing_bell_blocks_ascent_then_lower_landing_and_stairs_work_after_reload() {
    let mut game = new_journey();
    to_pass(&mut game);
    for index in [1, 0] {
        bell(&mut game, index);
        ride(&mut game);
    }
    wind(&mut game, Target::Wheel(5));
    until(&mut game, walk(UP), |state| state.pos.z <= VENT.z);
    frame(&mut game, jump(UP));
    assert!(!game.rise);
    until(&mut game, walk(UP), |state| state.pos.z <= 3.5);
    wind(&mut game, Target::Up);
    frame(&mut game, jump(UP));
    until(&mut game, walk(UP), |state| {
        assert!(!state.rise && state.pos.y < SAFE[7].y);
        state.grounded
    });
    until(&mut game, walk(DOWN), |state| state.pos.z >= 8.);
    bell(&mut game, 2);
    ride(&mut game);
    updraft(&mut game);
    wind(&mut game, Target::Up);
    until(&mut game, walk(UP), |state| state.pos.z <= 1.);
    fold(&mut game);
    until(&mut game, Keys::default(), |state| state.grounded);
    assert_eq!(game.save.safe, 7);
    let mut game = resume(game);
    until(&mut game, walk(RIGHT), |state| state.pos.x >= 7.);
    wind(&mut game, Target::Wheel(6));
    until(&mut game, walk(RIGHT), |state| state.pos.x >= 11.8);
    until(&mut game, walk(UP), |state| state.pos.z <= -1.3);
    until(&mut game, walk(RIGHT), |state| state.pos.x >= 13.3);
    until(&mut game, walk(UP), |state| state.pos.z <= -8.);
    until(&mut game, walk(LEFT), |state| state.pos.x <= 5.);
    assert_eq!(game.pos.y, SAFE[8].y);
    frame(&mut game, walk(UP));
    wind(&mut game, Target::Tower);
    ending(&mut game, [1, 0, 2], false);
}

fn hop(game: &mut Game, direction: Vec2) {
    frame(game, jump(direction));
    assert!(!game.grounded);
    until(game, walk(direction), |state| state.grounded);
    assert_ne!(game.cue, Some(Cue::Splash));
}

fn reef_edge(game: &mut Game) {
    to_causeway(game);
    until(game, walk(RIGHT), |state| state.pos.x >= 46.5);
    until(game, walk(DOWN), |state| state.pos.z >= 9.3);
}

#[test]
fn low_tide_crosses_all_reefs_without_combat_and_unlocks_the_walkway() {
    let mut game = new_journey();
    to_pass(&mut game);
    reef_edge(&mut game);
    assert!(!platform_active(&game, Tile::Shortcut));
    until(&mut game, Keys::default(), |state| state.tide() > 2.3);
    until(&mut game, Keys::default(), |state| state.tide() <= 1.9);
    assert!(platform_active(&game, Tile::Reef));
    let start = game.time;
    let diagonal = (RIGHT + DOWN).normalize();
    frame(&mut game, jump(diagonal));
    until(&mut game, walk(diagonal), |state| state.pos.z >= 12.);
    until(&mut game, Keys::default(), |state| state.grounded);
    assert_eq!(game.pos.y, 1.9);
    for edge in [49.8, 54.6] {
        until(&mut game, walk(RIGHT), |state| state.pos.x >= edge);
        hop(&mut game, RIGHT);
        assert_eq!(game.pos.y, 1.9);
    }
    until(&mut game, walk(RIGHT), |state| state.pos.x >= 59.5);
    until(&mut game, walk(UP), |state| state.pos.z <= 10.8);
    hop(&mut game, RIGHT);
    assert_eq!(game.pos.y, 3.);
    assert!(game.time - start < 6.);
    until(&mut game, walk(UP), |state| state.pos.z <= 8.);
    until(&mut game, walk(RIGHT), |state| state.screen == Screen::Talk);
    assert_eq!(game.flip, [0.; 3]);
    dialogue(&mut game, Story::Rung(2));
    assert!(platform_active(&game, Tile::Shortcut));
    until(&mut game, walk(UP), |state| state.pos.z <= 5.6);
    until(&mut game, walk(LEFT), |state| state.pos.x <= 54.);
    assert_eq!(game.pos.y, 3.08);
    until(&mut game, walk(LEFT), |state| state.pos.x <= 42.);
    assert!(game.grounded);
    assert_eq!(game.save.order, [2]);
}

#[test]
fn high_tide_washes_out_then_allows_a_wind_retry() {
    let mut game = new_journey();
    to_pass(&mut game);
    reef_edge(&mut game);
    until(&mut game, Keys::default(), |state| state.tide() > 2.3);
    assert!(!platform_active(&game, Tile::Reef));
    let diagonal = (RIGHT + DOWN).normalize();
    frame(&mut game, jump(diagonal));
    until(&mut game, walk(diagonal), |state| {
        state.cue == Some(Cue::Splash)
    });
    assert_eq!(game.pos, SAFE[5]);
    wait(&mut game, 1);
    until(&mut game, walk(UP), |state| state.pos.x >= 44.);
    blow_crabs(&mut game, UP);
    dialogue(&mut game, Story::Rung(2));
}

fn mill_roof(game: &mut Game) {
    climb(game, UP);
    assert_eq!(game.save.kite, 1);
    until(game, walk(LEFT), |state| state.pos.x <= -60.);
    assert_eq!(game.save.shards & 1, 1);
    until(game, walk(DOWN), |state| !state.grounded);
    until(game, Keys::default(), |state| state.grounded);
    until(game, walk(LEFT), |state| state.near_bell == Some(0));
    assert_eq!(game.cue, Some(Cue::Bell(0)));
    ride(game);
}

fn to_child(game: &mut Game) {
    until(game, walk(DOWN), |state| state.pos.z >= 12.);
    until(game, walk(LEFT), |state| state.pos.x <= 0.);
    until(game, walk(DOWN), |state| state.screen == Screen::Talk);
}

#[test]
fn shards_extend_stamina_and_returning_the_kite_unlocks_the_pair() {
    let mut game = new_journey();
    to_pass(&mut game);
    bell(&mut game, 0);
    until(&mut game, walk(RIGHT), |state| state.pos.x >= -58.3);
    mill_roof(&mut game);
    assert_eq!(game.save.order, [0]);
    assert_eq!(game.energy(), 6.5);
    let mut game = resume(game);
    bell(&mut game, 1);
    until(&mut game, walk(LEFT), |state| state.pos.x <= -17.);
    climb(&mut game, LEFT);
    until(&mut game, walk(UP), |state| state.pos.z <= -69.);
    assert_eq!(game.save.shards, 3);
    until(&mut game, walk(RIGHT), |state| !state.grounded);
    until(&mut game, Keys::default(), |state| state.grounded);
    until(&mut game, walk(RIGHT), |state| state.near_bell == Some(1));
    ride(&mut game);
    assert_eq!(game.energy(), 7.);
    bell(&mut game, 2);
    until(&mut game, walk(RIGHT), |state| state.pos.x >= 64.);
    until(&mut game, walk(DOWN), |state| state.pos.z >= 13.);
    assert_eq!(game.save.shards, 7);
    until(&mut game, walk(UP), |state| state.pos.z <= 11.6);
    hop(&mut game, UP);
    assert_eq!(game.near_bell, Some(2));
    ride(&mut game);
    assert_eq!(game.energy(), 7.5);
    assert_eq!(game.save.order, [0, 1, 2]);
    to_child(&mut game);
    dialogue(&mut game, Story::Gift);
    assert_eq!(game.save.kite, 2);
    let mut game = resume(game);
    to_pass(&mut game);
    upper_landing(&mut game);
    wind(&mut game, Target::Tower);
    ending(&mut game, [0, 1, 2], true);
}

#[test]
fn postgame_bridge_stays_open_for_late_delivery_and_replay() {
    let mut game = new_journey();
    to_pass(&mut game);
    let order = [2, 0, 1];
    for index in order {
        bell(&mut game, index);
        ride(&mut game);
    }
    upper_landing(&mut game);
    let mut game = resume(game);
    until(&mut game, walk(RIGHT), |state| state.pos.x >= 8.);
    wind(&mut game, Target::Wheel(7));
    until(&mut game, walk(LEFT), |state| state.pos.x <= 5.);
    frame(&mut game, walk(UP));
    wind(&mut game, Target::Tower);
    let original = game.lines();
    ending(&mut game, order, false);
    let mut game = resume(game);
    to_pass(&mut game);
    to_bridge(&mut game);
    until(&mut game, walk(LEFT), |state| state.pos.x <= -58.);
    assert_eq!(game.bottle, None);
    mill_roof(&mut game);
    to_child(&mut game);
    dialogue(&mut game, Story::Gift);
    let paired = game.lines();
    assert_ne!(paired.last(), original.last());
    ending(&mut game, order, true);
    until(&mut game, walk(DOWN), |state| state.screen == Screen::Talk);
    dialogue(&mut game, Story::Return);
    assert_eq!(game.lines(), paired);
    ending(&mut game, order, true);
}

#[test]
fn last_step_on_the_moving_board_still_restores_the_near_bank() {
    let mut game = new_journey();
    to_pass(&mut game);
    to_bridge(&mut game);
    catch_bridge(&mut game);
    until(&mut game, walk(LEFT), |state| state.pos.x <= -53.5);
    assert!(game.pos.x > -54. && game.grounded);
    assert_eq!(game.save.safe, 2);
    let restored = Game::new(game.save.clone(), true);
    assert_eq!(restored.pos, SAFE[2]);
    until(&mut game, walk(LEFT), |state| state.pos.x <= -54.1);
    assert_eq!(game.save.safe, 3);
}

#[test]
fn carried_wind_mistimed_catch_and_midbridge_release_all_allow_retry() {
    let mut game = new_journey();
    to_pass(&mut game);
    wind(&mut game, Target::Wheel(5));
    to_bridge(&mut game);
    assert_eq!(game.bottle, Some(5));
    wind(&mut game, Target::Up);
    until(&mut game, Keys::default(), |state| {
        state.grounded && state.swing.sin().abs() > 0.7
    });
    wind(&mut game, Target::Wheel(1));
    let angle = game.bridge_angle();
    assert_ne!(angle, 0.);
    assert!(!platform_active(&game, Tile::Board));
    wait(&mut game, 60);
    assert_eq!(game.bridge_angle(), angle);
    wind(&mut game, Target::Up);
    until(&mut game, Keys::default(), |state| state.grounded);
    catch_bridge(&mut game);
    until(&mut game, walk(LEFT), |state| state.pos.x <= -50.);
    wind(&mut game, Target::Up);
    assert_eq!(game.still, 1.);
    wait(&mut game, 59);
    assert!(game.still > 0.);
    assert!(platform_active(&game, Tile::Board));
    until(&mut game, Keys::default(), |state| {
        state.cue == Some(Cue::Splash)
    });
    assert!(!platform_active(&game, Tile::Board));
    assert_eq!(game.pos, SAFE[2]);
    assert_eq!(game.bottle, None);
    assert!(!game.save.bridge);
    wait(&mut game, 1);
    until(&mut game, walk(UP), |state| state.pos.x <= -43.6);
    catch_bridge(&mut game);
    until(&mut game, walk(UP), |state| state.pos.x <= -55.6);
    assert_eq!(game.save.safe, 3);
    let mut game = resume(game);
    until(&mut game, walk(UP), |state| state.pos.x <= -63.);
    assert!(game.save.order.is_empty());
    until(&mut game, walk(DOWN), |state| state.pos.x >= -55.8);
    wind(&mut game, Target::Wheel(2));
    wait(&mut game, 1);
    wind(&mut game, Target::Up);
    until(&mut game, Keys::default(), |state| state.grounded);
    wind(&mut game, Target::Wheel(2));
    frame(&mut game, walk(UP));
    wind(&mut game, Target::Mill);
    assert!(game.dirty && game.save.bridge);
    let mut game = resume(game);
    until(&mut game, walk(UP), |state| state.screen == Screen::Talk);
    assert!(game.dirty);
    dialogue(&mut game, Story::Rung(0));
    let mut game = resume(game);
    until(&mut game, walk(UP), |state| state.cue == Some(Cue::Bell(0)));
    wait(&mut game, 30);
    assert_eq!(game.screen, Screen::Play);
    assert_eq!(game.save.order, [0]);
    assert!(!game.dirty);
}

#[test]
fn falls_miss_loses_bottle_then_early_launch_reaches_bell() {
    let mut game = new_journey();
    to_pass(&mut game);
    to_falls(&mut game);
    until(&mut game, walk(UP), |state| state.cue == Some(Cue::Splash));
    assert_eq!(game.pos, SAFE[4]);
    assert_eq!(game.chosen, 1);
    assert_eq!(game.bottle, None);
    assert_eq!(game.stamina, 6.);
    climb_falls(&mut game);
    fly_to_bell(&mut game);
    dialogue(&mut game, Story::Rung(1));
    ride(&mut game);
}

#[test]
fn shove_and_dash_clear_the_causeway_without_wind() {
    let mut game = new_journey();
    to_pass(&mut game);
    to_causeway(&mut game);
    for (index, east) in [49.6, 52.1, 54.6].into_iter().enumerate() {
        until(&mut game, walk(RIGHT), |state| state.pos.x >= east);
        frame(
            &mut game,
            Keys {
                shove: true,
                ..walk(RIGHT)
            },
        );
        assert_eq!(game.cue, Some(Cue::Flip));
        assert!(game.flip[index] > 0.);
    }
    frame(
        &mut game,
        Keys {
            cancel: true,
            ..walk(RIGHT)
        },
    );
    assert_eq!(game.cue, Some(Cue::Dash));
    until(&mut game, walk(RIGHT), |state| state.screen == Screen::Talk);
    dialogue(&mut game, Story::Rung(2));
}

#[test]
fn tutorial_blocks_departure_until_player_turns_back_and_launches_the_kite() {
    let mut game = pier();
    until(&mut game, walk(UP), |state| state.pos.z <= 48.);
    frame(&mut game, walk(UP));
    assert_eq!(game.pos.z, 48.);
    wind(&mut game, Target::Empty);
    assert_eq!(game.cue, Some(Cue::Confirm));
    until(&mut game, walk(DOWN), |state| state.pos.z >= 55.);
    wind(&mut game, Target::Wheel(0));
    wait(&mut game, 1);
    wind(&mut game, Target::Up);
    assert!(!game.save.taught);
    until(&mut game, Keys::default(), |state| state.grounded);
    wind(&mut game, Target::Wheel(0));
    frame(&mut game, walk(UP));
    wind(&mut game, Target::Kite);
    dialogue(&mut game, Story::Hope);
    until(&mut game, walk(UP), |state| state.pos.z < 48.);
    assert!(game.save.taught);
}

#[test]
fn camera_turns_pause_and_muted_journey() {
    let mut game = new_journey();
    to_pass(&mut game);
    let clockwise = Keys {
        look: RIGHT,
        ..Keys::default()
    };
    let counterclockwise = Keys {
        look: LEFT,
        ..Keys::default()
    };
    until(&mut game, clockwise, |state| state.yaw > 1.56);
    let east = game.pos.x;
    frame(&mut game, walk(UP));
    assert!(game.pos.x > east);
    until(&mut game, counterclockwise, |state| state.yaw < 0.01);
    frame(&mut game, walk(LEFT));
    let paused = (game.pos, game.time);
    frame(
        &mut game,
        Keys {
            start: true,
            ..Keys::default()
        },
    );
    assert_eq!(game.screen, Screen::Pause);
    for _ in 0..4 {
        frame(
            &mut game,
            Keys {
                menu: 1,
                ..walk(DOWN)
            },
        );
        wait(&mut game, 1);
    }
    frame(&mut game, jump(Vec2::ZERO));
    assert!(!game.sound);
    wait(&mut game, 120);
    frame(
        &mut game,
        Keys {
            cancel: true,
            ..Keys::default()
        },
    );
    assert_eq!(game.screen, Screen::Play);
    assert_eq!((game.pos, game.time), paused);
    let order = [1, 2, 0];
    for index in order {
        bell(&mut game, index);
        ride(&mut game);
    }
    upper_landing(&mut game);
    wind(&mut game, Target::Tower);
    ending(&mut game, order, false);
    assert!(!game.sound);
}

#[test]
fn exhausted_glide_folds_and_splash_restores_stamina() {
    let mut game = new_journey();
    to_pass(&mut game);
    to_falls(&mut game);
    wind(&mut game, Target::Up);
    frame(&mut game, jump(LEFT));
    assert!(game.glide);
    let start = game.time;
    until(&mut game, walk(LEFT), |state| !state.glide);
    assert!((5.95..6.05).contains(&(game.time - start)));
    assert_eq!(game.stamina, 0.);
    assert!(!game.grounded);
    frame(&mut game, jump(LEFT));
    assert!(!game.glide);
    until(&mut game, Keys::default(), |state| {
        state.cue == Some(Cue::Splash)
    });
    assert_eq!(game.pos, SAFE[4]);
    assert_eq!(game.stamina, 6.);
    assert_eq!(game.target(), Target::Wheel(3));
}

#[test]
fn gliding_away_from_a_bell_clears_the_ride_prompt_and_action() {
    let mut game = new_journey();
    to_pass(&mut game);
    bell(&mut game, 2);
    frame(&mut game, jump(LEFT));
    wait(&mut game, 2);
    frame(&mut game, jump(LEFT));
    until(&mut game, walk(LEFT), |state| state.pos.x <= 58.3);
    assert!(game.glide);
    assert_eq!(game.near_bell, None);
    frame(
        &mut game,
        Keys {
            shove: true,
            ..Keys::default()
        },
    );
    assert!(game.ride.is_none());
    assert!(game.shove > 0.);
}

#[test]
fn mill_crosswind_prevents_skipping_the_lock() {
    let mut game = new_journey();
    to_pass(&mut game);
    to_bridge(&mut game);
    until(&mut game, walk(LEFT), |state| state.pos.x <= -45.9);
    frame(&mut game, jump(LEFT));
    wait(&mut game, 1);
    frame(&mut game, jump(LEFT));
    until(&mut game, walk(LEFT), |state| {
        state.cue == Some(Cue::Splash)
    });
    assert_eq!(game.pos, SAFE[2]);
    assert!(!game.save.bridge);
}

#[test]
fn falls_rope_is_a_persistent_shortcut() {
    let mut game = new_journey();
    assert!(!platform_active(&game, Tile::Rope));
    to_pass(&mut game);
    bell(&mut game, 1);
    let mut game = resume(game);
    assert!(platform_active(&game, Tile::Rope));
    until(&mut game, walk(RIGHT), |state| state.pos.x >= -9.1);
    until(&mut game, walk(UP), |state| state.pos.z <= -64.3);
    until(&mut game, walk(LEFT), |state| state.pos.x <= -11.1);
    climb(&mut game, UP);
    assert_eq!(game.pos.y, 9.2);
    until(&mut game, walk(LEFT), |state| state.pos.x <= -14.);
    until(&mut game, walk(UP), |state| state.near_bell == Some(1));
    assert_eq!(game.save.order, [1]);
}
