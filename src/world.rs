//! The game on the engine's ECS (`DECISIONS.md`, 2026-11-17, "The game moves onto the engine's
//! ECS"): an `engine-ecs` world and its phases, playing as the struct did (`tests/parity.rs`).
//! Port step P1 made the whole [`Vignette`] one resource; P2 moved the wanderer onto an entity
//! ([`Wanderer`]), P3 the thorn-beetle ([`ThornBeetle`]), and P5 the lantern ([`Lamp`]), each
//! piece of folding paper ([`PaperFold`]) and each light-sealed door ([`SealedDoor`]), the pieces
//! with their solid boxes (`engine_glue::SolidBody`) kept in the level's solids
//! (`engine_glue::Scenery`) by `engine_glue::sync_solids` instead of rebuilding the solids.
//!
//! A step runs, in order: `begin` (the clocks and the restart), `pieces_to_solids` (each piece's
//! solid box on while it blocks) and `sync_solids`, `move_wanderer`, `finish_before_beetle` (the
//! wanderer's sounds and bursts, the lantern), `step_beetle`, `finish_after_beetle` (a touch of
//! the beetle, the ending, the clips), then P6's render sync: `follow_camera` (the camera and the
//! scene's step, time and view) and `place_scene` (every node placed). The systems that need the
//! lantern and the pieces take them from their entities as [`Pieces`] and give them back.

use engine_ecs::component::Component;
use engine_ecs::entity::Entity;
use engine_ecs::query::Query;
use engine_ecs::schedule::{IntoSystem, Phase, Phases, Res, ResMut};
use engine_ecs::world::World;
use engine_glue::{Scenery, SolidBody, SolidLinks, sync_solids};
use engine_platform::input::InputFrame;

use crate::lantern::{Door, Fold, Lantern};
use crate::vignette::{
    Action, Beetle, Halfway, Hero, Lamp, Moved, PaperFold, Pieces, SealedDoor, ThornBeetle,
    Vignette, Wanderer, level_solids, piece_box,
};

impl Component for Wanderer {}
impl Component for ThornBeetle {}
impl Component for Lamp {}
impl Component for PaperFold {}
impl Component for SealedDoor {}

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

fn begin(
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
    mut parts: PartsQuery,
    mut begun: ResMut<Begun>,
) {
    let mut pieces = gather(&mut parts);
    wanderers.for_each(|w| {
        beetles.for_each(|tb| begun.0 = vignette.begin_step(w, tb, &mut pieces));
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
    input: Res<StepInput>,
    begun: Res<Begun>,
    scenery: Res<Scenery>,
    mut wanderers: Query<&mut Wanderer>,
    mut movement: ResMut<Movement>,
) {
    movement.0 = None;
    if let Some((dt, playing)) = begun.0 {
        wanderers.for_each(|w| {
            movement.0 = Some(Vignette::move_wanderer(
                w, &scenery.0, &input.0, dt, playing,
            ));
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_before_beetle(
    input: Res<StepInput>,
    begun: Res<Begun>,
    mut movement: ResMut<Movement>,
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
    mut parts: PartsQuery,
    mut midway: ResMut<Midway>,
) {
    midway.0 = None;
    let (Some((dt, playing)), Some(moved)) = (begun.0, movement.0.take()) else {
        return;
    };
    let mut pieces = gather(&mut parts);
    let mut moved = Some(moved);
    wanderers.for_each(|w| {
        beetles.for_each(|tb| {
            if let Some(moved) = moved.take() {
                midway.0 = Some(vignette.finish_before_beetle(
                    w,
                    tb,
                    &mut pieces,
                    &input.0,
                    dt,
                    playing,
                    moved,
                ));
            }
        })
    });
    scatter(pieces, &mut parts);
}

fn step_beetle(
    begun: Res<Begun>,
    midway: Res<Midway>,
    mut vignette: ResMut<Vignette>,
    mut beetles: Query<&mut ThornBeetle>,
    mut parts: PartsQuery,
) {
    if let (Some((dt, _)), Some(_)) = (begun.0, &midway.0) {
        let pieces = gather(&mut parts);
        beetles.for_each(|tb| vignette.step_beetle(tb, &pieces, dt));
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

/// Render sync (port step P6): the camera follows the wanderer and the scene takes its step,
/// time and view; on a step that didn't restart (a restart places everything itself).
fn follow_camera(
    begun: Res<Begun>,
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&Wanderer>,
) {
    if let Some((dt, _)) = begun.0 {
        wanderers.for_each(|w| vignette.follow_camera(w, dt));
    }
}

/// Render sync (port step P6): every node placed for this step, after the camera; on a step
/// that didn't restart.
fn place_scene(
    begun: Res<Begun>,
    mut vignette: ResMut<Vignette>,
    mut wanderers: Query<&mut Wanderer>,
    mut beetles: Query<&mut ThornBeetle>,
    mut parts: PartsQuery,
) {
    if begun.0.is_none() {
        return;
    }
    let mut pieces = gather(&mut parts);
    wanderers.for_each(|w| {
        beetles.for_each(|tb| vignette.place_scene(w, tb, &mut pieces));
    });
    scatter(pieces, &mut parts);
}

impl Play {
    /// The game, its first room with every power and the try-out pieces when `tryout`
    /// ([`Vignette::with_tryout`]).
    pub fn new(tryout: bool) -> Play {
        Play::from_parts(Vignette::with_tryout(tryout))
    }

    /// The game from its vignette, wanderer, beetle and pieces.
    pub fn from_parts(
        (vignette, wanderer, beetle, pieces): (Vignette, Wanderer, ThornBeetle, Pieces),
    ) -> Play {
        let mut world = World::new();
        // The level's fixed solids; the pieces' boxes join them through their entities.
        world.insert_resource(Scenery(level_solids(&vignette.ground)));
        world.insert_resource(SolidLinks::default());
        world.insert_resource(vignette);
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
        let mut map = engine_platform::input::ActionMap::new();
        crate::vignette::bind(&mut map);
        world.insert_resource(StepInput(map.take_step()));
        world.insert_resource(Begun(None));
        world.insert_resource(Movement(None));
        world.insert_resource(Midway(None));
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
        &self
            .world
            .resource::<Scenery>()
            .expect("the scenery is a resource from the start")
            .0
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
