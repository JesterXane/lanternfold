//! The wanderer's movement (`docs/plan.md`, step 3; `SPEC.md`, "Movement"), now the engine's
//! platformer controller (AgenticEngine `DECISIONS.md`, 2026-11-18, "Track C, the platformer
//! controller" and "Track C step 1, the port"). lanternfold keeps its own tuning,
//! `data/movement.toml`, since the engine ships none.

pub use engine_platformer::{Body, Controls, Event, Powers, Reach, Tuning, reach, read_tuning};

/// The tuning, built in.
/// The tuning, built in: `tuning/movement` in [`crate::data`].
pub fn tuning_text() -> &'static str {
    crate::data::text("tuning/movement")
}

/// The built-in tuning.
pub fn tuning() -> Tuning {
    read_tuning(tuning_text()).expect("data/movement.toml reads")
}
