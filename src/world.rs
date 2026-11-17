//! The game on the engine's ECS (`DECISIONS.md`, 2026-11-17, "The game moves onto the engine's
//! ECS"): an `engine-ecs` world and its phases, playing exactly as the struct did
//! (`tests/parity.rs`). Port step P1 made the whole [`Vignette`] one resource; P2 moved the
//! wanderer onto an entity ([`Wanderer`]) and split the step into three systems: `begin` (the
//! clocks and the restart), `move_wanderer` (its movement) and `finish` (the rest). Later steps
//! move more of the vignette out into entities and systems.

use engine_ecs::component::Component;
use engine_ecs::entity::Entity;
use engine_ecs::query::Query;
use engine_ecs::schedule::{IntoSystem, Phase, Phases, Res, ResMut};
use engine_ecs::world::World;
use engine_platform::input::InputFrame;

use crate::vignette::{Action, Hero, Moved, Vignette, Wanderer};

impl Component for Wanderer {}

/// This step's input, for the systems.
pub struct StepInput(pub InputFrame<Action>);

/// What `begin` found: the step's scaled seconds and whether the game is being played; none
/// when the game restarted, which ends the step.
pub struct Begun(pub Option<(f64, bool)>);

/// What `move_wanderer` gave, for `finish`.
pub struct Movement(pub Option<Moved>);

/// The world and the systems that step it.
pub struct Play {
    world: World,
    phases: Phases,
    wanderer: Entity,
}

fn begin(
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
    mut begun: ResMut<Begun>,
) {
    wanderers.for_each(|w| begun.0 = vignette.begin_step(w));
}

fn move_wanderer(
    input: Res<StepInput>,
    begun: Res<Begun>,
    vignette: Res<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
    mut movement: ResMut<Movement>,
) {
    movement.0 = None;
    if let Some((dt, playing)) = begun.0 {
        wanderers.for_each(|w| {
            movement.0 = Some(Vignette::move_wanderer(
                w,
                vignette.solids(),
                &input.0,
                dt,
                playing,
            ));
        });
    }
}

fn finish(
    input: Res<StepInput>,
    begun: Res<Begun>,
    mut movement: ResMut<Movement>,
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
) {
    if let (Some((dt, playing)), Some(moved)) = (begun.0, movement.0.take()) {
        let mut moved = Some(moved);
        wanderers.for_each(|w| {
            if let Some(moved) = moved.take() {
                vignette.finish_step(w, &input.0, dt, playing, moved);
            }
        });
    }
}

impl Play {
    /// The game, its first room with every power and the try-out pieces when `tryout`
    /// ([`Vignette::with_tryout`]).
    pub fn new(tryout: bool) -> Play {
        Play::from_parts(Vignette::with_tryout(tryout))
    }

    /// The game from its vignette and wanderer.
    pub fn from_parts((vignette, wanderer): (Vignette, Wanderer)) -> Play {
        let mut world = World::new();
        world.insert_resource(vignette);
        let wanderer = world.spawn((wanderer,));
        let mut map = engine_platform::input::ActionMap::new();
        crate::vignette::bind(&mut map);
        world.insert_resource(StepInput(map.take_step()));
        world.insert_resource(Begun(None));
        world.insert_resource(Movement(None));
        let mut phases = Phases::new();
        phases.add(Phase::Physics, begin);
        phases.add(Phase::Physics, move_wanderer.after("begin"));
        phases.add(Phase::Physics, finish.after("move_wanderer"));
        phases
            .build(&mut world)
            .unwrap_or_else(|errors| panic!("the game's systems: {errors:?}"));
        Play {
            world,
            phases,
            wanderer,
        }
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

    /// The wanderer, from its entity.
    pub fn wanderer(&self) -> &Wanderer {
        self.world
            .get::<Wanderer>(self.wanderer)
            .expect("the wanderer is never despawned")
    }

    /// The wanderer's state.
    pub fn hero(&self) -> &Hero {
        &self.wanderer().hero
    }

    /// How near harm is, for the score ([`Vignette::danger`]).
    pub fn danger(&self) -> f32 {
        self.vignette().danger(self.wanderer())
    }
}

/// The vignette's own state, read through the game (a porting convenience while its parts move
/// into the world; the port's last step removes it).
impl std::ops::Deref for Play {
    type Target = Vignette;

    fn deref(&self) -> &Vignette {
        self.vignette()
    }
}

impl Default for Play {
    fn default() -> Self {
        Play::from_parts(Vignette::new())
    }
}
