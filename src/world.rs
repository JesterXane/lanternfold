//! The game on the engine's ECS (`DECISIONS.md`, 2026-11-17, "The game moves onto the engine's
//! ECS"): an `engine-ecs` world and its phases, playing as the struct did (`tests/parity.rs`).
//!
//! The port moved the game, step by step, out of one struct: the wanderer ([`Wanderer`], P2), the
//! thorn-beetle ([`ThornBeetle`], P3), the lantern ([`Lamp`]) and each piece of folding paper
//! ([`PaperFold`]) and light-sealed door ([`SealedDoor`], P5) onto entities, the pieces with their
//! solid boxes (`engine_glue::SolidBody`) kept in the level's solids (`engine_glue::Scenery`) by
//! `engine_glue::sync_solids`; and, at P7, the rest into resources: what is drawn ([`Stage`]),
//! how the run stands ([`Run`]), what was heard ([`Sounds`]) and the ground ([`Ground`]).
//!
//! A step runs, in order: `begin` (the clocks and the restart), `pieces_to_solids` (each piece's
//! solid box on while it blocks) and `sync_solids`, `move_wanderer`, `finish_before_beetle` (the
//! wanderer's sounds and bursts, the lantern), `step_beetle`, `finish_after_beetle` (a touch of
//! the beetle, the ending, the clips), then render sync (P6): `follow_camera` (the camera and the
//! scene's step, time and view) and `place_scene` (every node placed). Each system that runs the
//! game's rules borrows the resources it needs as a [`Ctx`]; those that need the lantern and the
//! pieces take them from their entities as [`Pieces`] and give them back.

use engine_core::camera::Camera;
use engine_ecs::component::Component;
use engine_ecs::entity::Entity;
use engine_ecs::query::Query;
use engine_ecs::schedule::{IntoSystem, Phase, Phases, Res, ResMut};
use engine_ecs::world::World;
use engine_glue::{Scenery, SolidBody, SolidLinks, sync_solids};
use engine_platform::input::{ActionMap, InputFrame};
use engine_render::scene::Scene;

use crate::lantern::{Door, Fold, Lantern};
use crate::vignette::{
    Action, Beetle, Built, Ctx, Ground, Halfway, Heard, Hero, Lamp, Moved, PaperFold, Pieces, Run,
    SealedDoor, Sounds, Stage, ThornBeetle, Wanderer, bind, build, build_default, level_solids,
    piece_box,
};

impl Component for Wanderer {}
impl Component for ThornBeetle {}
impl Component for Lamp {}
impl Component for PaperFold {}
impl Component for SealedDoor {}

/// One step's input and what its systems hand on to each other (one resource, so that each
/// system stays within the ECS's eight parameters): the step's scaled seconds and whether the
/// game is being played (none when it restarted, which ends the step), what the wanderer's
/// movement gave, and what the finish before the beetle left.
pub struct StepState {
    pub input: InputFrame<Action>,
    pub begun: Option<(f64, bool)>,
    pub movement: Option<Moved>,
    pub midway: Option<Halfway>,
    /// Whether the wanderer double jumped this step, for the pictured pages (`crate::pages`).
    pub double_jumped: bool,
    /// What the wanderer's movement did this step, for the play tool (`crate::play`).
    pub events: Vec<crate::movement::Event>,
}

/// The world and the systems that step it.
pub struct Play {
    world: World,
    phases: Phases,
    wanderer: Entity,
    beetle: Entity,
    lamp: Entity,
    folds: Vec<Entity>,
    doors: Vec<Entity>,
}

/// Every entity's lantern, fold or door, if it has one.
type PartsQuery<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static mut Lamp>,
        Option<&'static mut PaperFold>,
        Option<&'static mut SealedDoor>,
    ),
>;

/// The lantern and the pieces from their entities, the pieces in their order.
fn gather(parts: &mut PartsQuery) -> Pieces {
    let (mut lamp, mut folds, mut doors) = (None, Vec::new(), Vec::new());
    parts.for_each(|(l, f, d)| {
        if let Some(l) = l {
            lamp = Some(l.clone());
        }
        if let Some(f) = f {
            folds.push(f.clone());
        }
        if let Some(d) = d {
            doors.push(d.clone());
        }
    });
    folds.sort_by_key(|f: &PaperFold| f.index);
    doors.sort_by_key(|d: &SealedDoor| d.index);
    Pieces {
        lamp: lamp.expect("the lantern is never despawned"),
        folds,
        doors,
    }
}

/// The lantern and the pieces back onto their entities.
fn scatter(pieces: Pieces, parts: &mut PartsQuery) {
    parts.for_each(|(l, f, d)| {
        if let Some(l) = l {
            *l = pieces.lamp.clone();
        }
        if let Some(f) = f {
            *f = pieces.folds[f.index].clone();
        }
        if let Some(d) = d {
            *d = pieces.doors[d.index].clone();
        }
    });
}

/// The resources a system's [`Ctx`] borrows.
macro_rules! ctx {
    ($stage:ident, $run:ident, $sounds:ident, $ground:ident) => {
        Ctx {
            stage: &mut $stage,
            run: &mut $run,
            heard: &mut $sounds.0,
            ground: &$ground,
        }
    };
}

#[allow(clippy::too_many_arguments)]
fn begin(
    mut step: ResMut<StepState>,
    mut stage: ResMut<Stage>,
    mut run: ResMut<Run>,
    mut sounds: ResMut<Sounds>,
    ground: Res<Ground>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
    mut parts: PartsQuery,
) {
    let mut pieces = gather(&mut parts);
    let mut ctx = ctx!(stage, run, sounds, ground);
    wanderers.for_each(|w| {
        beetles.for_each(|tb| step.begun = ctx.begin_step(w, tb, &mut pieces));
    });
    scatter(pieces, &mut parts);
}

/// Each piece's solid box is on while the piece blocks the way.
fn pieces_to_solids(mut pieces: Query<(&mut SolidBody, Option<&PaperFold>, Option<&SealedDoor>)>) {
    pieces.for_each(|(solid, fold, door)| {
        let blocking = fold.map(|f| f.blocking).or(door.map(|d| d.blocking));
        if let Some(blocking) = blocking {
            solid.enabled = blocking;
        }
    });
}

fn move_wanderer(
    mut step: ResMut<StepState>,
    scenery: Res<Scenery>,
    mut wanderers: Query<&mut Wanderer>,
) {
    step.movement = None;
    step.double_jumped = false;
    step.events.clear();
    if let Some((dt, playing)) = step.begun {
        let mut moved = None;
        wanderers.for_each(|w| {
            moved = Some(Ctx::move_wanderer(w, &scenery.0, &step.input, dt, playing));
        });
        step.double_jumped = moved
            .as_ref()
            .is_some_and(|m: &Moved| m.events.contains(&crate::movement::Event::DoubleJumped));
        step.events = moved
            .as_ref()
            .map_or(Vec::new(), |m: &Moved| m.events.clone());
        step.movement = moved;
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_before_beetle(
    mut step: ResMut<StepState>,
    mut stage: ResMut<Stage>,
    mut run: ResMut<Run>,
    mut sounds: ResMut<Sounds>,
    ground: Res<Ground>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
    mut parts: PartsQuery,
) {
    step.midway = None;
    let (Some((dt, playing)), Some(moved)) = (step.begun, step.movement.take()) else {
        return;
    };
    let mut pieces = gather(&mut parts);
    let mut ctx = ctx!(stage, run, sounds, ground);
    let mut moved = Some(moved);
    let mut midway = None;
    wanderers.for_each(|w| {
        beetles.for_each(|tb| {
            if let Some(moved) = moved.take() {
                midway = Some(ctx.finish_before_beetle(
                    w,
                    tb,
                    &mut pieces,
                    &step.input,
                    dt,
                    playing,
                    moved,
                ));
            }
        })
    });
    step.midway = midway;
    scatter(pieces, &mut parts);
}

fn step_beetle(
    step: Res<StepState>,
    mut stage: ResMut<Stage>,
    mut run: ResMut<Run>,
    mut sounds: ResMut<Sounds>,
    ground: Res<Ground>,
    mut beetles: Query<&mut ThornBeetle>,
) {
    if let (Some((dt, _)), Some(_)) = (step.begun, &step.midway) {
        let mut ctx = ctx!(stage, run, sounds, ground);
        beetles.for_each(|tb| ctx.step_beetle(tb, dt));
    }
}

fn finish_after_beetle(
    mut step: ResMut<StepState>,
    mut stage: ResMut<Stage>,
    mut run: ResMut<Run>,
    mut sounds: ResMut<Sounds>,
    ground: Res<Ground>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
) {
    let (Some((dt, playing)), Some(halfway)) = (step.begun, step.midway.take()) else {
        return;
    };
    let mut ctx = ctx!(stage, run, sounds, ground);
    let mut halfway = Some(halfway);
    wanderers.for_each(|w| {
        beetles.for_each(|tb| {
            if let Some(halfway) = halfway.take() {
                ctx.finish_after_beetle(w, tb, dt, playing, halfway);
            }
        })
    });
}

/// Render sync (port step P6): the camera follows the wanderer and the scene takes its step,
/// time and view; on a step that didn't restart (a restart places everything itself).
fn follow_camera(
    step: Res<StepState>,
    mut stage: ResMut<Stage>,
    mut run: ResMut<Run>,
    mut sounds: ResMut<Sounds>,
    ground: Res<Ground>,
    mut wanderers: Query<&Wanderer>,
) {
    if let Some((dt, _)) = step.begun {
        let mut ctx = ctx!(stage, run, sounds, ground);
        wanderers.for_each(|w| ctx.follow_camera(w, dt));
    }
}

/// Render sync (port step P6): every node placed for this step, after the camera; on a step
/// that didn't restart.
#[allow(clippy::too_many_arguments)]
fn place_scene(
    step: Res<StepState>,
    mut stage: ResMut<Stage>,
    mut run: ResMut<Run>,
    mut sounds: ResMut<Sounds>,
    ground: Res<Ground>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
    mut parts: PartsQuery,
) {
    if step.begun.is_none() {
        return;
    }
    let mut pieces = gather(&mut parts);
    let mut ctx = ctx!(stage, run, sounds, ground);
    wanderers.for_each(|w| {
        beetles.for_each(|tb| ctx.place_scene(w, tb, &mut pieces));
    });
    scatter(pieces, &mut parts);
}

/// The pictured pages: the double jump's folds away once the double jump is used, and shows
/// the jump's button for the device used last (AgenticEngine track L step 4).
fn show_pages(
    step: Res<StepState>,
    mut stage: ResMut<Stage>,
    mut pages: ResMut<crate::pages::Pages>,
) {
    let Some((dt, _)) = step.begun else {
        return;
    };
    pages.step(&mut stage.scene, &step.input, dt, step.double_jumped);
}

impl Play {
    /// The game, its first room with every power and the try-out pieces when `tryout`
    /// ([`build`]).
    pub fn new(tryout: bool) -> Play {
        Play::from_built(build(tryout))
    }

    /// The game from what [`build`] made: its resources inserted and its entities spawned.
    pub fn from_built(built: Built) -> Play {
        let Built {
            stage,
            run,
            ground,
            heard,
            wanderer,
            beetle,
            pieces,
            tryout,
        } = built;
        let mut stage = stage;
        // The pictured pages, on the stage's screen pass (AgenticEngine track L step 4).
        let pages = crate::pages::Pages::new(&mut stage.scene, tryout);
        let mut world = World::new();
        // The level's fixed solids; the pieces' boxes join them through their entities.
        world.insert_resource(Scenery(level_solids(&ground)));
        world.insert_resource(SolidLinks::default());
        world.insert_resource(stage);
        world.insert_resource(run);
        world.insert_resource(ground);
        world.insert_resource(Sounds(heard));
        world.insert_resource(pages);
        let wanderer = world.spawn((wanderer,));
        let beetle = world.spawn((beetle,));
        let lamp = world.spawn((pieces.lamp,));
        let solid = |rect, blocking| SolidBody {
            aabb: piece_box(rect),
            layer: 1,
            enabled: blocking,
        };
        let folds = pieces
            .folds
            .into_iter()
            .map(|f| {
                let body = solid(f.fold.rect, f.blocking);
                world.spawn((f, body))
            })
            .collect();
        let doors = pieces
            .doors
            .into_iter()
            .map(|d| {
                let body = solid(d.door.rect, d.blocking);
                world.spawn((d, body))
            })
            .collect();
        let mut map = ActionMap::new();
        bind(&mut map);
        world.insert_resource(StepState {
            input: map.take_step(),
            begun: None,
            movement: None,
            midway: None,
            double_jumped: false,
            events: Vec::new(),
        });
        let mut phases = Phases::new();
        phases.add(Phase::Physics, begin);
        phases.add(Phase::Physics, pieces_to_solids.after("begin"));
        phases.add(Phase::Physics, sync_solids.after("pieces_to_solids"));
        phases.add(Phase::Physics, move_wanderer.after("sync_solids"));
        phases.add(Phase::Physics, finish_before_beetle.after("move_wanderer"));
        phases.add(Phase::Physics, step_beetle.after("finish_before_beetle"));
        phases.add(Phase::Physics, finish_after_beetle.after("step_beetle"));
        phases.add(Phase::Physics, follow_camera.after("finish_after_beetle"));
        phases.add(Phase::Physics, place_scene.after("follow_camera"));
        phases.add(Phase::Physics, show_pages.after("place_scene"));
        phases
            .build(&mut world)
            .unwrap_or_else(|errors| panic!("the game's systems: {errors:?}"));
        Play {
            world,
            phases,
            wanderer,
            beetle,
            lamp,
            folds,
            doors,
        }
    }

    /// One simulation step.
    pub fn step(&mut self, input: &InputFrame<Action>) {
        self.world
            .resource_mut::<StepState>()
            .expect("the step's state is a resource from the start")
            .input = input.clone();
        self.phases.run_step(&mut self.world);
    }

    fn resource<T: Send + Sync + 'static>(&self) -> &T {
        self.world
            .resource::<T>()
            .expect("the game's resources are there from the start")
    }

    /// The world itself, for the agent's service (AgenticEngine track D+Q step 6c).
    #[cfg(feature = "agent")]
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// The wanderer's and the lantern's entities, for the agent's tools.
    #[cfg(feature = "agent")]
    pub fn entities(&self) -> (Entity, Entity) {
        (self.wanderer, self.lamp)
    }

    /// Whether an agent has asked for the debug overlay (`engine_glue::agent::DebugView`).
    #[cfg(feature = "agent")]
    pub fn debug_view(&self) -> bool {
        self.world
            .resource::<engine_glue::agent::DebugView>()
            .is_some_and(|d| d.0)
    }

    /// What the wanderer's movement did on the last step.
    pub fn events(&self) -> &[crate::movement::Event] {
        &self.resource::<StepState>().events
    }

    /// The pictured pages.
    pub fn pages(&self) -> &crate::pages::Pages {
        self.resource::<crate::pages::Pages>()
    }

    /// What is drawn.
    pub fn stage(&self) -> &Stage {
        self.resource::<Stage>()
    }

    /// The scene, for the host to draw.
    pub fn scene(&self) -> &Scene {
        &self.stage().scene
    }

    /// The camera.
    pub fn camera(&self) -> &Camera {
        &self.stage().camera
    }

    /// How the run stands.
    pub fn run(&self) -> &Run {
        self.resource::<Run>()
    }

    /// The lives left.
    pub fn lives(&self) -> u32 {
        self.run().lives
    }

    /// The ground: the floor and the mound.
    pub fn ground(&self) -> &Ground {
        self.resource::<Ground>()
    }

    /// What was heard this step.
    pub fn heard(&self) -> &[Heard] {
        &self.resource::<Sounds>().0
    }

    /// How dark the fade is ([`Run::fade`]).
    pub fn fade(&self) -> f64 {
        self.run().fade()
    }

    /// The wanderer, from its entity.
    pub fn wanderer(&self) -> &Wanderer {
        self.world
            .get::<Wanderer>(self.wanderer)
            .expect("the wanderer is never despawned")
    }

    /// Sets the wanderer's movement tuning: the dev build's reload of `data/movement.toml` hands
    /// each good save here (AgenticEngine track C step 4), and play changes at once.
    pub fn set_tuning(&mut self, t: crate::movement::Tuning) {
        self.world
            .get_mut::<Wanderer>(self.wanderer)
            .expect("the wanderer is never despawned")
            .tuning = t;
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

    /// The lantern, from its entity.
    pub fn lantern(&self) -> &Lamp {
        self.world
            .get::<Lamp>(self.lamp)
            .expect("the lantern is never despawned")
    }

    /// The lantern's flare and charge.
    pub fn lamp(&self) -> Lantern {
        self.lantern().lamp
    }

    /// The folding paper's states, in their order.
    pub fn folds(&self) -> Vec<Fold> {
        self.folds
            .iter()
            .filter_map(|&e| self.world.get::<PaperFold>(e).map(|f| f.fold))
            .collect()
    }

    /// The light-sealed doors' states, in their order.
    pub fn doors(&self) -> Vec<Door> {
        self.doors
            .iter()
            .filter_map(|&e| self.world.get::<SealedDoor>(e).map(|d| d.door))
            .collect()
    }

    /// The level's solids now, the pieces' boxes among them.
    pub fn solids(&self) -> &engine_physics::Solids {
        &self.resource::<Scenery>().0
    }

    /// How near harm is, for the score ([`Run::danger`]).
    pub fn danger(&self) -> f32 {
        self.run()
            .danger(self.ground(), self.wanderer(), self.thorn_beetle())
    }
}

impl Default for Play {
    fn default() -> Self {
        Play::from_built(build_default())
    }
}
