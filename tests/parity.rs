//! The ECS port's parity harness (port step P0; `DECISIONS.md`, 2026-11-17, "The game moves onto
//! the engine's ECS"): two scripted runs, their state hashed at checkpoints, against goldens
//! recorded from the `Vignette` struct before the port. Every later port step keeps these
//! hashes; a golden that changes means the game's behaviour changed, and its commit says why.
//!
//! The porting session's choices (not asked): what is hashed is the frame's whole `Debug` text
//! (every drawn node's place, look and light), the lives, the lantern, the folds and the doors;
//! the runs are the try-out run of `lanternfold-shots lantern` (every power on, the first room's
//! paper pieces, its input reacting to the game as that run's does) and a plain walk through the
//! first room (hold right, a jump every 90 steps).

use engine_core::state_hash::StateHasher;
use engine_platform::input::{ActionMap, InputEvent, Key};
use lanternfold::vignette::{self, Action, HERO_SIZE, VIEW};
use lanternfold::world::Play;

/// Where the hashes are taken: every 100 steps and at the end.
const EVERY: u32 = 100;

/// The game's state as one hash: the frame drawn now and what the frame doesn't show.
fn hash(game: &Play) -> u64 {
    let frame = game.scene().frame(1.0, VIEW);
    let state = format!(
        "{frame:?}\nlives {}\nlamp {:?}\nfolds {:?}\ndoors {:?}",
        game.lives(),
        game.lamp(),
        game.folds(),
        game.doors()
    );
    let mut hasher = StateHasher::new();
    hasher.write_bytes(state.as_bytes());
    hasher.finish()
}

fn press(map: &mut ActionMap<Action>, key: Key, down: bool) {
    map.handle(if down {
        InputEvent::KeyDown { key, repeat: false }
    } else {
        InputEvent::KeyUp { key }
    });
}

/// `steps` steps of `game`, `script` pressing keys before each; the hash at each checkpoint.
fn run(
    mut play: Play,
    steps: u32,
    mut script: impl FnMut(u32, &Play, &mut ActionMap<Action>),
) -> Vec<(u32, u64)> {
    let mut map: ActionMap<Action> = ActionMap::new();
    vignette::bind(&mut map);
    // Stepped through the ECS world (port steps P1 and P2), as the game is.
    let mut hashes = Vec::new();
    for step in 0..steps {
        script(step, &play, &mut map);
        play.step(&map.take_step());
        let done = step + 1;
        if done % EVERY == 0 || done == steps {
            hashes.push((done, hash(&play)));
        }
    }
    hashes
}

/// The try-out run, as `lanternfold-shots lantern` plays it (`src/shots.rs`, `lantern_run`).
fn tryout_run() -> Vec<(u32, u64)> {
    let (mut jump_held, mut flare_held, mut flared_beetle) = (0u32, 0u32, false);
    run(Play::new(true), 820, move |step, game, map| {
        if step == 10 {
            press(map, Key::ArrowRight, true);
        }
        let hero = game.hero();
        let stopped = hero.vel.0.abs() < 1.0 && hero.vel.1.abs() < 1.0;
        let blocked = step > 40 && ((stopped && hero.on_ground) || hero.body.wall != 0.0);
        let stuck = step > 40 && stopped;
        let door_ahead = game
            .doors()
            .iter()
            .any(|d| d.solid() && (0.0..20.0).contains(&(d.rect.x - (hero.pos.0 + HERO_SIZE.0))));
        let beetle_ahead = {
            let (body, _) = game.beetle().body(game.ground());
            (0.0..60.0).contains(&(body.0 - (hero.pos.0 + HERO_SIZE.0)))
        };
        let wants_flare = (blocked && door_ahead) || (!flared_beetle && beetle_ahead);
        if flare_held == 0 && wants_flare && game.lamp().ready() {
            flared_beetle |= beetle_ahead;
            flare_held = 2;
            press(map, Key::KeyF, true);
        } else if flare_held > 0 {
            flare_held -= 1;
            if flare_held == 0 {
                press(map, Key::KeyF, false);
            }
        }
        if jump_held == 0 && (blocked || stuck) && !door_ahead {
            jump_held = 14;
            press(map, Key::Space, true);
        } else if jump_held > 0 {
            jump_held -= 1;
            if jump_held == 0 {
                press(map, Key::Space, false);
            }
        }
    })
}

/// A plain walk through the first room: right held from step 10, a 14-step jump every 90 steps.
fn walk_run() -> Vec<(u32, u64)> {
    run(Play::new(false), 600, |step, _, map| {
        if step == 10 {
            press(map, Key::ArrowRight, true);
        }
        if step >= 30 && (step - 30) % 90 == 0 {
            press(map, Key::Space, true);
        }
        if step >= 44 && (step - 44) % 90 == 0 {
            press(map, Key::Space, false);
        }
    })
}

/// Recorded from the `Vignette` struct before the port (P0), and again at P4 when the forest
/// giant was removed (`DECISIONS.md`, Nov 17, "The ECS port, P4"). Each `(step, hash)`.
const TRYOUT: [(u32, u64); 9] = [
    (100, 0x08e2a16fc2a5baf2),
    (200, 0x31c10ff8b833fabe),
    (300, 0x67a7b0bf31dee55e),
    (400, 0xb8042c8ea6741f7a),
    (500, 0x557510662fb43cc2),
    (600, 0xa7ef90d4dc770b54),
    (700, 0x2219f79b5fd0e577),
    (800, 0x0ad66fa2f2a31366),
    (820, 0x9b5b9f4fa34d0bfb),
];
const WALK: [(u32, u64); 6] = [
    (100, 0xccce16386551db36),
    (200, 0xeae9127af89e9206),
    (300, 0x9821727fd4563048),
    (400, 0xf710f2c4b906225b),
    (500, 0x198dd60400a8733a),
    (600, 0x10f114a2df0b8c53),
];

#[test]
fn the_tryout_run_keeps_its_hashes() {
    let got = tryout_run();
    assert_eq!(got, TRYOUT, "got {got:#x?}");
}

#[test]
fn the_walk_keeps_its_hashes() {
    let got = walk_run();
    assert_eq!(got, WALK, "got {got:#x?}");
}

#[test]
fn a_run_hashes_the_same_twice() {
    assert_eq!(walk_run(), walk_run());
}
