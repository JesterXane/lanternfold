//! A tuning swapped in while playing (AgenticEngine track C; `DECISIONS.md` there, 2026-11-18,
//! "Track C's demo, and lanternfold's reload"): the dev build reloads `data/movement.toml` and hands
//! each good save to `Play::set_tuning`, and play changes at once.

use engine_platform::input::{ActionMap, InputEvent, Key};
use lanternfold::movement::tuning;
use lanternfold::vignette::{self, Action};
use lanternfold::world::Play;

/// How far the wanderer runs right in `steps` steps with its run speed set to `run`.
fn ran(run: Option<f64>, steps: u32) -> f64 {
    let mut play = Play::new(false);
    if let Some(run) = run {
        let mut t = tuning();
        t.run = run;
        play.set_tuning(t);
    }
    let mut map: ActionMap<Action> = ActionMap::new();
    vignette::bind(&mut map);
    let start = play.hero().center().0;
    map.handle(InputEvent::KeyDown {
        key: Key::ArrowRight,
        repeat: false,
    });
    for _ in 0..steps {
        play.step(&map.take_step());
    }
    play.hero().center().0 - start
}

#[test]
fn a_faster_run_set_while_playing_takes_effect_at_once() {
    let (built_in, faster) = (ran(None, 60), ran(Some(600.0), 60));
    assert_eq!(play_tuning_run(), tuning().run);
    assert!(faster > built_in + 100.0, "{built_in} then {faster}");
}

fn play_tuning_run() -> f64 {
    Play::new(false).wanderer().tuning.run
}
