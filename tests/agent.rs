//! lanternfold's agent tools (AgenticEngine track D+Q step 6c; its `DECISIONS.md`, 2026-11-30, "Track
//! D+Q step 6, the agent tools and the rough report" and "Track D+Q step 6c, lanternfold's
//! approvals"): the engine's standard operations over this game's world, and the approval card's
//! text. Run with `--features agent`.

#![cfg(feature = "agent")]

use std::cell::Cell;
use std::rc::Rc;

use engine_ecs_agent::{AgentConfig, Service};
use engine_glue::agent::{DebugView, register_game_tools};
use engine_platform::timing::Clock;
use lanternfold::agent::{card_text, tools};
use lanternfold::world::Play;

#[derive(Clone, Default)]
struct FakeClock(Rc<Cell<u64>>);

impl Clock for FakeClock {
    fn now_ns(&self) -> u64 {
        self.0.get()
    }
}

fn setup() -> (Service, Play, FakeClock) {
    let mut play = Play::new(true);
    play.world_mut().insert_resource(DebugView(false));
    let mut service = Service::new(AgentConfig::default());
    register_game_tools(&mut service, tools(&play));
    (service, play, FakeClock::default())
}

#[test]
fn the_tools_read_this_game() {
    let (mut service, mut play, clock) = setup();
    let handle = service.handle();
    let rooms = handle.send("rooms.list", "{}");
    let powers = handle.send("powers.get", "{}");
    let check = handle.send("reach.check", "{}");
    service.serve(play.world_mut(), &clock);
    assert_eq!(
        rooms.try_take().unwrap().unwrap(),
        r#"{"rooms":["lanternfold/room-1"],"current":"lanternfold/room-1"}"#
    );
    assert_eq!(
        powers.try_take().unwrap().unwrap(),
        r#"{"paper":true,"double-jump":true,"wall-jump":true,"dash":true,"glide":true}"#
    );
    let report = check.try_take().unwrap().unwrap();
    assert!(
        report.contains("lanternfold/room-1: 2 ways, 0 with problems"),
        "{report}"
    );
}

#[test]
fn the_tools_change_this_game_once_approved() {
    let (mut service, mut play, clock) = setup();
    let handle = service.handle();
    let session = handle.open_session(&service.token(), "claude").unwrap();
    let teleport = handle.send_as(session, "player.teleport", r#"{"x": 1200, "y": 900}"#);
    service.serve(play.world_mut(), &clock);
    // Waiting, the card says what is asked.
    let waiting = service.approvals();
    let (asks, keys) = card_text(&waiting[0]);
    // No colon: the cut-paper capitals have none (the demo's d2 still).
    assert_eq!(asks, "CLAUDE ASKS FOR PLAYER.TELEPORT");
    assert_eq!(keys, "Y APPROVE   A ALLOW ALL   N REFUSE");
    handle.approve(waiting[0].id, true);
    service.serve(play.world_mut(), &clock);
    assert!(teleport.try_take().unwrap().is_ok());
    let hero = play.hero();
    assert_eq!(
        (hero.pos.0 + 28.0, hero.pos.1 + 120.0),
        (1200.0, 900.0),
        "its feet where asked"
    );
    let off = handle.send_as(
        session,
        "powers.set",
        r#"{"powers": {"paper": false, "dash": false}}"#,
    );
    let debug = handle.send_as(session, "debug.view", r#"{"on": true}"#);
    service.serve(play.world_mut(), &clock);
    assert!(off.try_take().unwrap().is_ok() && debug.try_take().unwrap().is_ok());
    assert!(!play.lantern().paper && !play.wanderer().powers.dash);
    assert!(play.wanderer().powers.double_jump, "the rest stay");
    assert!(play.debug_view());
}

/// The window's side (track D+Q step 6c): served each step; while a write waits, the card shows
/// over the play and the Y, A and N keys answer it; with the view asked for, the solids are the
/// scene's debug shapes.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_card_shows_while_a_write_waits_and_the_keys_answer_it() {
    use engine_platform::input::Key;
    use engine_render::scene::Visual;
    use lanternfold::agent::{Agent, CARD_MESHES};
    let mut play = Play::new(true);
    let mut agent = Agent::new(&mut play, false);
    let card = |play: &Play| {
        play.scene()
            .frame(1.0, (1920.0, 1080.0))
            .screen
            .items
            .iter()
            .filter(
                |i| matches!(i.visual, Visual::Mesh { mesh, .. } if CARD_MESHES.contains(&mesh)),
            )
            .count()
    };
    let handle = agent.handle();
    let session = handle.open_session(&agent.token(), "claude").unwrap();
    let ticket = handle.send_as(session, "debug.view", r#"{"on": true}"#);
    agent.after_step(&mut play);
    assert_eq!(card(&play), 3, "the card's paper and its two lines");
    assert_eq!(agent.take_shapes().len(), 3, "its shapes to load");
    // Top right, clear of the tutorial page (which ends near x 1190, the demo's d2 still) and inside
    // the 1920 by 1080 screen.
    let (x0, y0, x1, y1) = agent.card_box().expect("a card");
    assert!(x0 > 1200.0 && x1 <= 1920.0 && y0 >= 0.0 && y1 < 300.0, "{:?}", (x0, y0, x1, y1));
    // A key the card doesn't use passes on; Y answers.
    assert!(!agent.key(Key::KeyQ));
    assert!(agent.key(Key::KeyY));
    agent.after_step(&mut play);
    assert!(ticket.try_take().unwrap().is_ok());
    assert_eq!(card(&play), 0, "answered, the card goes");
    assert!(!agent.key(Key::KeyY), "no card, Y is the game's");
    assert!(play.debug_view());
    assert!(
        !play.scene().frame(1.0, (1920.0, 1080.0)).debug.is_empty(),
        "the solids drawn"
    );
}
