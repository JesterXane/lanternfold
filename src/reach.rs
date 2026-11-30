//! Room 1's try-out for the engine's reachability checker (AgenticEngine track D step 3; its
//! `DECISIONS.md`, 2026-11-19, "Track D step 3, lanternfold's checks", and 2026-11-30, "Track D
//! step 3, lanternfold's room 1 and map").
//!
//! [`Tryout`] is the room's pieces as lanternfold's own moves leave them:
//! - the paper power (`paper`) unfolds the folds: a fold bears weight only fully unfolded, so its box
//!   is solid only with it held;
//! - the flare (`flare`) opens the light-sealed door: shut, its box blocks the way.
//!
//! The try-out's areas and ways are in `data/rooms/room-1.room.toml`, and [`check`] proves them in
//! [`BOUNDS`].

use engine_core::vec::IVec2;
use engine_physics::{Aabb, GroundLine, SolidBox, Solids};
use engine_platformer::Tuning;
use engine_reach::{Pieces, Problem, ROOM_BUDGET, RoomCheck};

use crate::lantern::Rect;
use crate::vignette::HERO_SIZE;

/// Where the wanderer may be: from the left wall to the right one (x 4870), and from the ceiling
/// (y −150) to the room's bottom. The room's own size reaches past its right wall, and its top
/// (y 0) is below the ceiling, so ordinary jumps would leave it (mine).
pub const BOUNDS: (f64, f64, f64, f64) = (0.0, -150.0, 4870.0, 1230.0);

/// Room 1's fixed solids and ground line, and its try-out pieces' boxes.
#[derive(Clone, Debug)]
pub struct Tryout {
    pub boxes: Vec<SolidBox>,
    pub points: Vec<IVec2>,
    pub folds: Vec<Rect>,
    pub doors: Vec<Rect>,
}

impl Tryout {
    /// Room 1 as its data file gives it.
    pub fn new() -> Tryout {
        let (boxes, points) = crate::room::static_solids();
        let (folds, doors) = crate::room::tryout();
        Tryout {
            boxes,
            points,
            folds: folds.iter().map(|f| f.rect).collect(),
            doors: doors.iter().map(|d| d.rect).collect(),
        }
    }
}

impl Default for Tryout {
    fn default() -> Tryout {
        Tryout::new()
    }
}

fn solid(r: &Rect) -> SolidBox {
    SolidBox {
        aabb: Aabb::new(
            IVec2::new(r.x.round() as i32, r.y.round() as i32),
            IVec2::new(r.w.round() as i32, r.h.round() as i32),
        ),
        layer: 1,
        height: None,
    }
}

impl Pieces for Tryout {
    fn knows(&self, name: &str) -> bool {
        matches!(name, "paper" | "flare")
    }

    fn solids(&self, held: &[String]) -> Solids {
        let has = |m: &str| held.iter().any(|h| h == m);
        let mut boxes = self.boxes.clone();
        if has("paper") {
            boxes.extend(self.folds.iter().map(solid));
        }
        if !has("flare") {
            boxes.extend(self.doors.iter().map(solid));
        }
        Solids::new(boxes, None, 64).with_lines(vec![GroundLine::new(self.points.clone(), 1)])
    }
}

/// Room 1's try-out ways proved over `tryout` with `tuning`, within a room's budget.
pub fn check(tuning: &Tuning, tryout: &Tryout) -> Vec<Problem> {
    room_check(tuning, tryout).problems
}

/// [`check`] with the steps used, for the printed report (`engine_reach::report`; the `reach`
/// binary, AgenticEngine track D step 4).
pub fn room_check(tuning: &Tuning, tryout: &Tryout) -> RoomCheck {
    engine_reach::check(
        &crate::room::ROOM,
        tryout,
        tuning,
        HERO_SIZE,
        BOUNDS,
        ROOM_BUDGET,
    )
}
