//! The game on the engine's ECS (`DECISIONS.md`, 2026-11-17, "The game moves onto the engine's
//! ECS"): an `engine-ecs` world and its phases, playing exactly as the struct did
//! (`tests/parity.rs`). Port step P1 made the whole [`Vignette`] one resource; P2 moved the
//! wanderer onto an entity ([`Wanderer`]) and P3 the thorn-beetle ([`ThornBeetle`]). A step runs
//! five systems in order: `begin` (the clocks and the restart), `move_wanderer` (its movement),
//! `finish_before_beetle` (its sounds and bursts, the lantern), `step_beetle` (the beetle's patrol)
//! and `finish_after_beetle` (a touch of it, the giant, the clips, the camera, the scene). Later
//! steps move more of the vignette out into entities and systems.

use engine_ecs::component::Component;
use engine_ecs::entity::Entity;
use engine_ecs::query::Query;
use engine_ecs::schedule::{IntoSystem, Phase, Phases, Res, ResMut};
use engine_ecs::world::World;
use engine_platform::input::InputFrame;

use crate::vignette::{Action, Beetle, Halfway, Hero, Moved, ThornBeetle, Vignette, Wanderer};

impl Component for Wanderer {}
impl Component for ThornBeetle {}

/// This step's input, for the systems.
pub struct StepInput(pub InputFrame<Action>);

/// What `begin` found: the step's scaled seconds and whether the game is being played; none
/// when the game restarted, which ends the step.
pub struct Begun(pub Option<(f64, bool)>);

/// What `move_wanderer` gave, for `finish_before_beetle`.
pub struct Movement(pub Option<Moved>);

/// What `finish_before_beetle` left, for `finish_after_beetle`.
pub struct Midway(pub Option<Halfway>);

/// The world and the systems that step it.
pub struct Play {
    world: World,
    phases: Phases,
    wanderer: Entity,
    beetle: Entity,
}

fn begin(
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
    mut begun: ResMut<Begun>,
) {
    wanderers.for_each(|w| beetles.for_each(|tb| begun.0 = vignette.begin_step(w, tb)));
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

fn finish_before_beetle(
    input: Res<StepInput>,
    begun: Res<Begun>,
    mut movement: ResMut<Movement>,
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
    mut midway: ResMut<Midway>,
) {
    midway.0 = None;
    let (Some((dt, playing)), Some(moved)) = (begun.0, movement.0.take()) else {
        return;
    };
    let mut moved = Some(moved);
    wanderers.for_each(|w| {
        beetles.for_each(|tb| {
            if let Some(moved) = moved.take() {
                midway.0 = Some(vignette.finish_before_beetle(w, tb, &input.0, dt, playing, moved));
            }
        })
    });
}

fn step_beetle(
    begun: Res<Begun>,
    midway: Res<Midway>,
    mut vignette: ResMut<Vignette>,
    mut beetles: Query<&mut ThornBeetle>,
) {
    if let (Some((dt, _)), Some(_)) = (begun.0, &midway.0) {
        beetles.for_each(|tb| vignette.step_beetle(tb, dt));
    }
}

fn finish_after_beetle(
    begun: Res<Begun>,
    mut midway: ResMut<Midway>,
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
) {
    let (Some((dt, playing)), Some(halfway)) = (begun.0, midway.0.take()) else {
        return;
    };
    let mut halfway = Some(halfway);
    wanderers.for_each(|w| {
        beetles.for_each(|tb| {
            if let Some(halfway) = halfway.take() {
                vignette.finish_after_beetle(w, tb, dt, playing, halfway);
            }
        })
    });
}

impl Play {
    /// The game, its first room with every power and the try-out pieces when `tryout`
    /// ([`Vignette::with_tryout`]).
    pub fn new(tryout: bool) -> Play {
        Play::from_parts(Vignette::with_tryout(tryout))
    }

    /// The game from its vignette, wanderer and beetle.
    pub fn from_parts((vignette, wanderer, beetle): (Vignette, Wanderer, ThornBeetle)) -> Play {
        let mut world = World::new();
        world.insert_resource(vignette);
        let wanderer = world.spawn((wanderer,));
        let beetle = world.spawn((beetle,));
        let mut map = engine_platform::input::ActionMap::new();
        crate::vignette::bind(&mut map);
        world.insert_resource(StepInput(map.take_step()));
        world.insert_resource(Begun(None));
        world.insert_resource(Movement(None));
        world.insert_resource(Midway(None));
        let mut phases = Phases::new();
        phases.add(Phase::Physics, begin);
        phases.add(Phase::Physics, move_wanderer.after("begin"));
        phases.add(Phase::Physics, finish_before_beetle.after("move_wanderer"));
        phases.add(Phase::Physics, step_beetle.after("finish_before_beetle"));
        phases.add(Phase::Physics, finish_after_beetle.after("step_beetle"));
        phases
            .build(&mut world)
            .unwrap_or_else(|errors| panic!("the game's systems: {errors:?}"));
        Play {
            world,
            phases,
            wanderer,
            beetle,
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

    /// The thorn-beetle, from its entity.
    pub fn thorn_beetle(&self) -> &ThornBeetle {
        self.world
            .get::<ThornBeetle>(self.beetle)
            .expect("the beetle is never despawned")
    }

    /// The beetle's state.
    pub fn beetle(&self) -> &Beetle {
        &self.thorn_beetle().beetle
    }

    /// How near harm is, for the score ([`Vignette::danger`]).
    pub fn danger(&self) -> f32 {
        self.vignette().danger(self.wanderer(), self.thorn_beetle())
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
