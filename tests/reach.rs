//! Room 1's try-out checked by the engine's reachability checker (AgenticEngine track D step 3; its
//! `DECISIONS.md`, 2026-11-19, "Track D step 3, lanternfold's checks", and 2026-11-30, "Track D
//! step 3, lanternfold's room 1 and map"): today's room has no problem; the try-out before the
//! Nov 17 fixes had a sequence break over the door and a step only a held jump cleared.

use lanternfold::lantern::Rect;
use lanternfold::reach::{Tryout, check};

/// lanternfold's tuning before Nov 17 (its commit 7d71bd1): a released jump cut at once to 0.3 of
/// its speed.
fn before_nov_17() -> engine_platformer::Tuning {
    engine_platformer::read_tuning(
        &lanternfold::movement::tuning_text()
            .replace("jump_cut = 0.4", "jump_cut = 0.3")
            .replace("tap_time = 0.11", "tap_time = 0.0"),
    )
    .unwrap()
}

#[test]
fn todays_tryout_has_no_problem() {
    let found = check(&lanternfold::movement::tuning(), &Tryout::new());
    assert_eq!(found, [], "{found:#?}");
}

#[test]
fn the_door_before_nov_17_is_passed_without_the_flare() {
    // Commit 2ec2e2b's before: the door 340 high in open sky, and no ceiling over the room.
    let mut tryout = Tryout::new();
    tryout.doors = vec![Rect::new(1500.0, 900.0 - 340.0, 70.0, 340.0)];
    tryout.boxes.retain(|b| b.aabb.pos.y > -1000);
    let found = check(&lanternfold::movement::tuning(), &tryout);
    assert!(
        found.iter().any(|p| matches!(
            p,
            engine_reach::Problem::Break { to, without, .. } if to == "beyond" && without == "flare"
        )),
        "{found:#?}"
    );
}

#[test]
fn the_first_step_before_nov_17_needs_a_held_jump() {
    // Commit 7d71bd1's before: the first step 150 high, and the old tap cut.
    let mut tryout = Tryout::new();
    tryout.folds[0] = Rect::new(700.0, 900.0 - 150.0, 160.0, 150.0);
    let found = check(&before_nov_17(), &tryout);
    assert!(
        found.iter().any(|p| matches!(
            p,
            engine_reach::Problem::HeldOnly { to, .. } if to == "step-1"
        )),
        "{found:#?}"
    );
}

/// AgenticEngine track D step 4 (its `DECISIONS.md`, 2026-11-30, "Track D step 4, the reach
/// report"): `cargo run --release --bin reach` prints this report.
#[test]
fn the_report_shows_both_ways_proved() {
    let c = lanternfold::reach::room_check(&lanternfold::movement::tuning(), &Tryout::new());
    let text = engine_reach::report(&lanternfold::room::ROOM, &c);
    assert!(
        text.starts_with("lanternfold/room-1: 2 ways, 0 with problems"),
        "{text}"
    );
    assert!(
        text.contains("start -> step-1, needs paper: proved"),
        "{text}"
    );
    assert!(
        text.contains("start -> beyond, needs flare, with paper, double-jump"),
        "{text}"
    );
    assert!(text.contains("escapes: none"), "{text}");
}
