//! lanternfold under the engine's play tool (AgenticEngine track D+Q step 5d; its `DECISIONS.md`,
//! 2026-11-30, "Track D+Q step 5, the play tool"): the game as a `Playable`, and track Q's done-when
//! run, today's try-out, where running right and tapping jump when blocked clears the first step.

use engine_play::{Script, run};
use lanternfold::play::PlayGame;

#[test]
fn the_game_names_its_actions_conditions_and_events() {
    use engine_play::Playable;
    let game = PlayGame::new(true);
    assert_eq!(game.actions(), ["left", "right", "jump", "dash", "flare"]);
    assert_eq!(game.conditions(), ["blocked", "on-ground", "beetle-ahead"]);
    assert!(game.events().contains(&"landed".to_string()));
}

#[test]
fn tapping_jump_when_blocked_clears_the_first_step() {
    let script = Script::read(lanternfold::data::text("play/first-step")).unwrap();
    let mut game = PlayGame::new(true);
    let log = run(&script, &mut game, |_, _, _| Ok(())).unwrap();
    let lines: Vec<String> = log.iter().map(|l| l.to_string()).collect();
    // Blocked once by the first step's face; one tap clears it, so it isn't blocked again there.
    let blocked = lines.iter().filter(|l| l.contains("when blocked")).count();
    assert!(blocked >= 1, "{lines:#?}");
    assert!(lines.iter().any(|l| l.ends_with(": jumped")), "{lines:#?}");
    // Past the first step (x 700 to 860) by the end.
    let (x, _) = game.play().hero().pos;
    assert!(
        x > 860.0,
        "the wanderer got past the first step: x {x}\n{lines:#?}"
    );
}

#[test]
fn landed_is_a_touch_down_not_every_step_on_the_ground() {
    use engine_play::Playable;
    let mut game = PlayGame::new(true);
    // Standing still: no landing after the first settle.
    let mut landed = 0;
    for _ in 0..30 {
        landed += game
            .step(&[], &[])
            .iter()
            .filter(|e| *e == "landed")
            .count();
    }
    assert!(landed <= 1, "standing: {landed}");
    // A jump: one landing when it comes down.
    let jump = vec!["jump".to_string()];
    let mut events = game.step(&jump, &jump);
    for _ in 0..90 {
        events.extend(game.step(&[], &[]));
    }
    assert_eq!(
        events.iter().filter(|e| *e == "landed").count(),
        1,
        "{events:?}"
    );
}
