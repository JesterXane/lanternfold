//! lanternfold, a pop-up storybook metroidvania: AgenticEngine's tech demo (`SPEC.md`).
//!
//! Step 1 (`docs/plan.md`): the engine's bar test (`../AgenticEngine/docs/design/bar-test.md`)
//! brought over as the first room: its dusk forest, the wanderer and the thorn-beetle (the bar
//! test's forest giant was removed at the ECS port's step P4), their art generated through M15 and
//! their characters cut-out bone rigs. Comments that cite
//! `DECISIONS.md` or the bar test's design without a path mean the engine's.

pub mod creatures;
pub mod cutout;
pub mod figure;
pub mod guardian;
pub mod lantern;
pub mod map;
pub mod movement;
pub mod paper;
pub mod sound;
pub mod thorn_beetle;
pub mod vignette;
pub mod wanderer;
pub mod world;
