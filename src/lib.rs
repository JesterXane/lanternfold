//! lanternfold, a pop-up storybook metroidvania: AgenticEngine's tech demo (`SPEC.md`).
//!
//! Step 1 (`docs/plan.md`): the engine's bar test (`../AgenticEngine/docs/design/bar-test.md`)
//! brought over as the first room: its dusk forest, the wanderer and the thorn-beetle (the bar
//! test's forest giant was removed at the ECS port's step P4), their art generated through M15 and
//! their characters cut-out bone rigs. Comments that cite
//! `DECISIONS.md` or the bar test's design without a path mean the engine's.

pub mod cutout;
pub mod data;
pub mod figure;
pub mod lantern;
pub mod map;
pub mod movement;
pub mod pages;
#[cfg(feature = "agent")]
pub mod agent;
pub mod paper;
pub mod play;
pub mod reach;
pub mod room;
pub mod sound;
pub mod textures;
pub mod thorn_beetle;
pub mod vignette;
pub mod wanderer;
pub mod world;
