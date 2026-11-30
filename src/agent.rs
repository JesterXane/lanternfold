//! lanternfold's agent tools (AgenticEngine track D+Q step 6c; its `DECISIONS.md`, 2026-11-30, "Track
//! D+Q step 6, the agent tools and the rough report" and "Track D+Q step 6c, lanternfold's
//! approvals"), behind the `agent` feature: the engine's standard operations
//! (`engine_glue::agent`) filled in with this game's world.
//!
//! - **rooms:** room 1, the only one.
//! - **teleport:** the wanderer's feet to a point, standing still, its body begun again there.
//! - **powers:** `paper` (the lantern's) and the controller's `double-jump`, `wall-jump`, `dash` and
//!   `glide`; the flare is the wanderer's from the start, so it isn't one.
//! - **check:** room 1's try-out (`crate::reach`), with the wanderer's tuning.
//!
//! [`card_text`] is what the in-game approval card says while an agent's write waits.

use engine_ecs::entity::Entity;
use engine_ecs::world::World;
use engine_ecs_agent::Approval;
use engine_glue::agent::{CheckInput, GameTools};

use crate::vignette::{HERO_SIZE, Lamp, Wanderer};
use crate::world::Play;

fn wanderer(world: &mut World, e: Entity) -> Result<&mut Wanderer, String> {
    world
        .get_mut::<Wanderer>(e)
        .ok_or_else(|| "no wanderer".into())
}

/// The tools over `play`'s world (its wanderer and lantern, which are never despawned).
pub fn tools(play: &Play) -> GameTools {
    let (w, l) = play.entities();
    GameTools {
        rooms: Box::new(|_| {
            let room = crate::room::ROOM.name.as_str().to_string();
            (vec![room.clone()], Some(room))
        }),
        teleport: Box::new(move |world, (x, y)| {
            let hero = &mut wanderer(world, w)?.hero;
            hero.pos = (x - HERO_SIZE.0 / 2.0, y - HERO_SIZE.1);
            hero.vel = (0.0, 0.0);
            hero.on_ground = false;
            hero.body = crate::movement::Body::new(hero.pos, HERO_SIZE);
            Ok(())
        }),
        powers: Box::new(move |world| {
            let paper = world.get::<Lamp>(l).is_some_and(|lamp| lamp.paper);
            let p = world
                .get::<Wanderer>(w)
                .map(|wd| wd.powers)
                .unwrap_or_default();
            vec![
                ("paper".into(), paper),
                ("double-jump".into(), p.double_jump),
                ("wall-jump".into(), p.wall_jump),
                ("dash".into(), p.dash),
                ("glide".into(), p.glide),
            ]
        }),
        set_powers: Box::new(move |world, changes| {
            for (name, on) in changes {
                if name == "paper" {
                    world.get_mut::<Lamp>(l).ok_or("no lantern")?.paper = *on;
                    continue;
                }
                let p = &mut wanderer(world, w)?.powers;
                match name.as_str() {
                    "double-jump" => p.double_jump = *on,
                    "wall-jump" => p.wall_jump = *on,
                    "dash" => p.dash = *on,
                    "glide" => p.glide = *on,
                    other => {
                        return Err(format!(
                            "no power named {other} (it has paper, double-jump, wall-jump, dash, glide)"
                        ));
                    }
                }
            }
            Ok(())
        }),
        check: Box::new(move |world| {
            let tuning = world
                .get::<Wanderer>(w)
                .map(|wd| wd.tuning)
                .ok_or("no wanderer")?;
            Ok(CheckInput {
                room: crate::room::ROOM.clone(),
                pieces: Box::new(crate::reach::Tryout::new()),
                tuning,
                body: HERO_SIZE,
                bounds: crate::reach::BOUNDS,
            })
        }),
    }
}

/// The approval card's two lines: who asks for what, and the keys (in capitals, as the card's
/// cut-paper letters draw them; mine).
pub fn card_text(approval: &Approval) -> (String, String) {
    (
        format!("{} ASKS FOR {}", approval.who, approval.op).to_uppercase(),
        "Y APPROVE   A ALLOW ALL   N REFUSE".into(),
    )
}

// ---- The window's side: the service served each step, the debug shapes, and the approval card.
// Native only: the MCP server is (no transport reaches a page), so the web build has no agent. ----

#[cfg(not(target_arch = "wasm32"))]
mod window;
#[cfg(not(target_arch = "wasm32"))]
pub use window::{Agent, CARD_MESHES};
