//! lanternfold under the engine's play tool (AgenticEngine track D+Q step 5d; its `DECISIONS.md`,
//! 2026-11-30, "Track D+Q step 5, the play tool" and "Track D+Q step 5c, the play tool's debug
//! view").
//!
//! [`PlayGame`] is the game as `engine_play::Playable` (mine, the names):
//! - **actions:** `left`, `right`, `jump`, `dash`, `flare`, given to the game as their first bound
//!   key going down and up;
//! - **conditions:** `blocked` (on the ground, against a wall the way it faces), `on-ground`, and
//!   `beetle-ahead` (the beetle within 600 ahead of it);
//! - **events:** the controller's: `jumped`, `double-jumped`, `wall-jumped`, `dashed`, `landed`,
//!   `clung`; and `landed` when it comes down onto the ground after being in the air (the
//!   controller reports `Landed` every step it stands).
//!
//! The `play` binary (`cargo run --release --features play --bin play -- <script> [out]`) runs a
//! script and writes its frames, sheet and log; the `play` feature turns on the debug overlay for
//! it alone, so the game's own builds stay without it (track A).

use engine_platform::input::{ActionMap, Button, InputEvent, Key};
use engine_play::Playable;

use crate::movement::Event;
use crate::vignette::{self, Action};
use crate::world::Play;

/// The actions, by the names scripts use.
const ACTIONS: [(&str, Action); 5] = [
    ("left", Action::Left),
    ("right", Action::Right),
    ("jump", Action::Jump),
    ("dash", Action::Dash),
    ("flare", Action::Flare),
];

/// How far ahead the beetle counts as ahead (mine).
const AHEAD: f64 = 600.0;

/// The game, its input map, and the actions held on the last step.
pub struct PlayGame {
    play: Play,
    map: ActionMap<Action>,
    held: Vec<String>,
    /// Whether the wanderer stood on the last step, for `landed`.
    grounded: bool,
}

impl PlayGame {
    /// The game, with every power and the try-out pieces when `tryout`.
    pub fn new(tryout: bool) -> PlayGame {
        let mut map = ActionMap::new();
        vignette::bind(&mut map);
        PlayGame {
            play: Play::new(tryout),
            map,
            held: Vec::new(),
            grounded: true,
        }
    }

    /// The game itself.
    pub fn play(&self) -> &Play {
        &self.play
    }

    /// The first key bound to `name`'s action.
    fn key(&self, name: &str) -> Option<Key> {
        let action = ACTIONS.iter().find(|(n, _)| *n == name)?.1;
        self.map
            .buttons_of(action)
            .into_iter()
            .find_map(|b| match b {
                Button::Key(k) => Some(k),
                _ => None,
            })
    }

    /// The debug overlay's shapes now: the solids and the wanderer's box.
    #[cfg(feature = "play")]
    pub fn debug_shapes(&self) -> engine_play::DebugShapes {
        let actor = self.play.hero().body.actor.aabb();
        engine_glue::debug_shapes(self.play.solids(), [actor])
    }
}

impl Playable for PlayGame {
    fn actions(&self) -> Vec<String> {
        ACTIONS.iter().map(|(n, _)| n.to_string()).collect()
    }

    fn conditions(&self) -> Vec<String> {
        ["blocked", "on-ground", "beetle-ahead"]
            .map(String::from)
            .to_vec()
    }

    fn events(&self) -> Vec<String> {
        [
            "jumped",
            "double-jumped",
            "wall-jumped",
            "dashed",
            "landed",
            "clung",
        ]
        .map(String::from)
        .to_vec()
    }

    fn condition(&self, name: &str) -> bool {
        let hero = self.play.hero();
        match name {
            "blocked" => hero.on_ground && hero.body.against_wall(hero.facing, self.play.solids()),
            "on-ground" => hero.on_ground,
            "beetle-ahead" => {
                let ahead = (self.play.beetle().x - hero.pos.0) * hero.facing;
                ahead > 0.0 && ahead < AHEAD
            }
            _ => false,
        }
    }

    fn step(&mut self, held: &[String], pressed: &[String]) -> Vec<String> {
        // Keys up for what is no longer held, or pressed again; down for what is newly held or
        // pressed.
        for name in &self.held {
            if (!held.contains(name) || pressed.contains(name))
                && let Some(key) = self.key(name)
            {
                self.map.handle(InputEvent::KeyUp { key });
            }
        }
        for name in held {
            if (!self.held.contains(name) || pressed.contains(name))
                && let Some(key) = self.key(name)
            {
                self.map.handle(InputEvent::KeyDown { key, repeat: false });
            }
        }
        self.held = held.to_vec();
        self.play.step(&self.map.take_step());
        // The controller reports `Landed` every step the body stands; a landing is coming down onto
        // the ground after being in the air, as the game itself counts it.
        let grounded = self.play.hero().on_ground;
        let landed = grounded && !self.grounded;
        self.grounded = grounded;
        let mut out: Vec<String> = self
            .play
            .events()
            .iter()
            .filter_map(|e| match e {
                Event::Jumped => Some("jumped"),
                Event::DoubleJumped => Some("double-jumped"),
                Event::WallJumped(_) => Some("wall-jumped"),
                Event::Dashed => Some("dashed"),
                Event::Clung(_) => Some("clung"),
                // No hazards here (AgenticEngine track B5b).
                Event::Landed(_) | Event::Hazard(_) => None,
            })
            .map(String::from)
            .collect();
        if landed {
            out.push("landed".into());
        }
        out
    }
}
