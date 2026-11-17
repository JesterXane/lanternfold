//! The game on the engine's ECS (port step P1; `DECISIONS.md`, 2026-11-17, "The game moves onto
//! the engine's ECS"): an `engine-ecs` world and its phases. For now the whole [`Vignette`] is one
//! resource, stepped by one system, so the game plays exactly as before (`tests/parity.rs`);
//! later steps move its parts out into entities, components and systems one at a time.

use engine_ecs::schedule::{Phase, Phases, Res, ResMut};
use engine_ecs::world::World;
use engine_platform::input::InputFrame;

use crate::vignette::{Action, Vignette};

/// This step's input, for the systems.
pub struct StepInput(pub InputFrame<Action>);

/// The world and the systems that step it.
pub struct Play {
    world: World,
    phases: Phases,
}

/// Steps the vignette by this step's input (until its parts become systems of their own).
fn step_vignette(input: Res<StepInput>, mut vignette: ResMut<Vignette>) {
    vignette.step(&input.0);
}

impl Play {
    /// The game, its first room with every power and the try-out pieces when `tryout`
    /// ([`Vignette::with_tryout`]).
    pub fn new(tryout: bool) -> Play {
        Play::from_vignette(Vignette::with_tryout(tryout))
    }

    /// The game around `vignette`.
    pub fn from_vignette(vignette: Vignette) -> Play {
        let mut world = World::new();
        world.insert_resource(vignette);
        let mut map = engine_platform::input::ActionMap::new();
        crate::vignette::bind(&mut map);
        world.insert_resource(StepInput(map.take_step()));
        let mut phases = Phases::new();
        phases.add(Phase::Physics, step_vignette);
        phases
            .build(&mut world)
            .unwrap_or_else(|errors| panic!("the game's systems: {errors:?}"));
        Play { world, phases }
    }

    /// One simulation step.
    pub fn step(&mut self, input: &InputFrame<Action>) {
        self.world.insert_resource(StepInput(input.clone()));
        self.phases.run_step(&mut self.world);
    }

    /// The vignette's state.
    pub fn vignette(&self) -> &Vignette {
        self.world
            .resource::<Vignette>()
            .expect("the vignette is a resource from the start")
    }

    pub fn vignette_mut(&mut self) -> &mut Vignette {
        self.world
            .resource_mut::<Vignette>()
            .expect("the vignette is a resource from the start")
    }
}

impl Default for Play {
    fn default() -> Self {
        Play::from_vignette(Vignette::default())
    }
}
