//! The vignette (`docs/design/bar-test.md`, step 6; `DECISIONS.md`, 2026-11-15, "The scene's
//! layout, the beetle's hit, the ending and the backdrop picks"): three screens of dusk forest, left
//! to right, the camera following the wanderer. It starts on the forest floor; mid-way the
//! thorn-beetle patrols a raised ledge; standing still at the end wall starts the ending (the
//! forest giant that lay there was removed at the ECS port's step P4, `DECISIONS.md`, Nov 17).
//!
//! The movement and jump are the sample game's (box against solid, flush stops, a jump only from
//! the ground), scaled to a 1920 by 1080 view; the game is a plain struct stepped at 60 Hz, its
//! scene built once and moved each step so the host interpolates between steps.

use crate::cutout::{self, PaperRig, Rig};
use crate::figure::{self, Clothes, Motion};
use crate::sound::{self, Audio};
use crate::textures::tex;
use crate::thorn_beetle;
use engine_audio::{Clock, Report, Sender};
use engine_combat::{CombatShapes, HitEffect, Layers, Vitals, meets};
use engine_core::bone_clip::BoneClip;
use engine_core::camera::{AxisRig, Bounds, Camera, CameraRig, OneSided, Smoothing, Target};
use engine_core::scaled_clock::ScaledClock;
use engine_core::skeleton::{Pose, Skeleton};
use engine_core::slots::Slot;
use engine_host::{AudioInfo, AudioSetup, Config, Game, Graphics, GraphicsConfig};
use engine_platform::input::{ActionMap, Button, InputFrame, Key, PadButton, PadSlot};
use engine_platform::viewport::{Fit, Viewport};
use engine_render::atlas::AtlasBuilder;
use engine_render::bloom::Bloom;
use engine_render::color::Color;
use engine_render::fog::Fog;
use engine_render::gpu::Gpu;
use engine_render::groups::{DepthBlur, LayerGroup};
use engine_render::image::Image;
use engine_render::light::{Light, PointLight, point_light_sample};
use engine_render::named::NamedAtlas;
use engine_render::particles::{Emitter, FireLights, Spawn};
use engine_render::probe::{self, LightArea, LightProbe, LightReading};
use engine_render::ramp::LayerRamp;
use engine_render::renderer::Renderer;
use engine_render::rig::{RigNodes, Skin, add_rig, add_slots};
use engine_render::scene::{NodeId, Pass, Rect, Scene, Sprite, TextureId, View, Visual};
use engine_render::simulation::Simulation;
use engine_render::spectacle::{Impact, Place, impact};
use engine_render::transform::Transform;

use crate::lantern::{self, Door, Fold, Folding, Kind, Lantern};
use crate::movement::{self, Body, Controls, Event, Powers, Tuning};
use crate::paper;
use engine_core::vec::IVec2;
use engine_physics::{Aabb, GroundLine, SolidBox};

/// The fixed step.
pub const STEP: f64 = 1.0 / 60.0;
/// The view, in world units (pixels at 1080p).
pub const VIEW: (f64, f64) = (1920.0, 1080.0);
/// The level's width: three screens.
pub const WIDTH: f64 = 5760.0;
/// The forest floor's top.
pub const FLOOR: f64 = 900.0;
/// The mound the beetle patrols (`DECISIONS.md`, 2026-11-15, "a painted mound for the ledge"):
/// its picture's left edge, and how far below the floor's grass line its base sits (the floor's
/// edge overlaps its foot, so it grows out of the ground).
pub const MOUND_X: f64 = 2150.0;
const MOUND_SINK: f64 = 20.0;
/// Its picture's base row (its earth's flat bottom).
const MOUND_BASE: f64 = 507.0;
/// The most the wanderer is drawn below its box to stand on a slope (world units).
const SETTLE_MOST: f64 = 18.0;
/// Where the wanderer may go no further right: the end wall.
pub const END: f64 = 4870.0;

/// The wanderer's box (width, height), its rig's scale, and its movement: it runs at `RUN`, and a
/// jump rises about 240 (twice its height) in 0.38 s.
pub const HERO_SIZE: (f64, f64) = (56.0, 120.0);
pub const HERO_SCALE: f64 = 0.14;
pub const RUN: f64 = 330.0;
pub const JUMP: f64 = 1260.0;
pub const GRAVITY: f64 = 3300.0;
/// How fast the figure eases into and out of its stride (its walking share a second), and how long
/// a landing's squash lasts.
const STRIDE_EASE: f64 = 6.0;
/// The change of speed (world units a second squared) that leans the figure fully into setting off
/// or stopping, and the speed below which it walks rather than runs. Its speed itself is
/// `movement`'s.
const ACCELERATION: f64 = 650.0;
const WALK_SPEED: f64 = 130.0;
const LANDING: f64 = 0.35;

/// Layers, back to front: the sky, the far trees, the mid trunks, the floor and ledge art, the
/// wanderer, the fern clumps in front.
const SKY_LAYER: i32 = -400;
const FAR_LAYER: i32 = -200;
const DISTANT_LAYER: i32 = -150;
const MID_LAYER: i32 = -100;
const GROUND_LAYER: i32 = 0;
/// The mound stands just behind the floor, which overlaps its foot.
const MOUND_LAYER: i32 = -2;
const HERO_LAYER: i32 = 40;
const NEAR_LAYER: i32 = 150;

/// The textures drawn here by name (`crate::textures`; AgenticEngine track P step 4): a small white
/// picture, tinted for the fade; the book (`DECISIONS.md`, 2026-11-15, "a pop-up book look"),
/// drawn at load: the paper's grain over the whole view, the stack of pages at the level's start,
/// the gutter's shadow at its end and the facing page; and the flare's ring.
const WHITE: &str = "book/white";
const GRAIN: &str = "book/grain";
const PAGES: &str = "book/pages";
const GUTTER: &str = "book/gutter";
const FACING: &str = "book/facing";
const RING: &str = "effect/ring";

macro_rules! art {
    ($path:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/", $path))
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Left,
    Right,
    Jump,
    /// The dash (`SPEC.md`, "Movement": Shift or X, RB).
    Dash,
    /// The lantern's flare (`SPEC.md`, "Movement": F or C, the west button).
    Flare,
}

/// Binds arrows or A/D and the d-pad to move, Space, Up, W or the bottom face button to jump.
pub fn bind(map: &mut ActionMap<Action>) {
    let bindings: [(Action, &[Key], PadButton); 5] = [
        (
            Action::Left,
            &[Key::ArrowLeft, Key::KeyA],
            PadButton::DPadLeft,
        ),
        (
            Action::Right,
            &[Key::ArrowRight, Key::KeyD],
            PadButton::DPadRight,
        ),
        (
            Action::Jump,
            &[Key::Space, Key::ArrowUp, Key::KeyW],
            PadButton::South,
        ),
        (
            Action::Dash,
            &[Key::ShiftLeft, Key::ShiftRight, Key::KeyX],
            PadButton::RightShoulder,
        ),
        (Action::Flare, &[Key::KeyF, Key::KeyC], PadButton::West),
    ];
    for (action, keys, button) in bindings {
        for &key in keys {
            map.bind_button(action, Button::Key(key));
        }
        map.bind_button(action, Button::Pad(PadSlot::Any, button));
    }
}

/// The level's solids for the engine's physics (`docs/plan.md`, step 3): walls at the start and
/// at the end wall, and the ground (the floor, with the mound's outline read from its picture) as
/// one ground line, a point every 8 units, so the mound's slopes are walked as slopes (lanternfold's
/// `DECISIONS.md`, Nov 16: slopes in the engine).
pub fn level_solids(ground: &Ground) -> engine_physics::Solids {
    with_pieces(ground, &[])
}

/// Room 1's fixed solids (the walls and the ceiling) and its ground line's points, as the physics
/// takes them (AgenticEngine track E step 5: room 1 as data).
pub fn static_solids(ground: &Ground) -> (Vec<SolidBox>, Vec<IVec2>) {
    let wall = |x: f64, w: f64| SolidBox {
        aabb: Aabb::new(IVec2::new(x as i32, -1000), IVec2::new(w as i32, 2000)),
        layer: 1,
        height: None,
    };
    let mut points = vec![IVec2::new(-400, FLOOR as i32)];
    for x in (0..=WIDTH as i32).step_by(8) {
        points.push(IVec2::new(x, ground.at(f64::from(x)).round() as i32));
    }
    points.push(IVec2::new(WIDTH as i32 + 400, FLOOR as i32));
    // The ceiling, just above the view: nothing is climbed out of the room over its top.
    let ceiling = SolidBox {
        aabb: Aabb::new(
            IVec2::new(-400, CEILING as i32 - 1000),
            IVec2::new(WIDTH as i32 + 800, 1000),
        ),
        layer: 1,
        height: None,
    };
    (vec![wall(-200.0, 200.0), wall(END, 400.0), ceiling], points)
}

/// The level's solids with `pieces` (boxes: unfolded paper, shut doors) among them.
pub fn with_pieces(ground: &Ground, pieces: &[lantern::Rect]) -> engine_physics::Solids {
    let (mut boxes, points) = static_solids(ground);
    boxes.extend(pieces.iter().map(|r| SolidBox {
        aabb: Aabb::new(
            IVec2::new(r.x.round() as i32, r.y.round() as i32),
            IVec2::new(r.w.round() as i32, r.h.round() as i32),
        ),
        layer: 1,
        height: None,
    }));
    engine_physics::Solids::new(boxes, None, 64).with_lines(vec![GroundLine::new(points, 1)])
}

/// Whether every power is on to try (`LANTERNFOLD_MOVES=all`): the movement, the paper power, and
/// the first room's try-out pieces (`paper::tryout`).
pub fn trying() -> bool {
    std::env::var("LANTERNFOLD_MOVES").is_ok_and(|v| v == "all")
}

/// The ground: the floor, and the mound's top read from its picture, a height a world pixel.
pub struct Ground {
    /// The ground's y from x 0, one a pixel; past either end, the floor.
    surface: Vec<f64>,
    /// The mound's level top, where the beetle walks: its first and last x.
    pub top: (f64, f64),
}

impl Ground {
    /// The floor, with the mound's outline: each column's first opaque row (its grass), smoothed
    /// over 15 pixels so a tuft isn't a step.
    pub fn new() -> Result<Ground, String> {
        let image = Image::decode_png(MOUND_PNG)?;
        let (w, h) = image.size();
        let alpha = image.rgba();
        let top_y = FLOOR + MOUND_SINK - MOUND_BASE;
        let rows: Vec<Option<f64>> = (0..w)
            .map(|x| {
                (0..h)
                    .find(|&y| alpha[((y * w + x) * 4 + 3) as usize] > 128)
                    .map(f64::from)
            })
            .collect();
        let mut surface = vec![FLOOR; WIDTH as usize + 1];
        let half = 7i64;
        for x in 0..i64::from(w) {
            let near: Vec<f64> = (x - half..=x + half)
                .filter_map(|i| rows.get(usize::try_from(i).ok()?).copied().flatten())
                .collect();
            if near.is_empty() || rows[x as usize].is_none() {
                continue;
            }
            let at = (MOUND_X as i64 + x) as usize;
            if at < surface.len() {
                let mean = near.iter().sum::<f64>() / near.len() as f64;
                surface[at] = (top_y + mean).min(FLOOR);
            }
        }
        // The level top: where the mound is within 30 of its highest.
        let highest = surface.iter().copied().fold(FLOOR, f64::min);
        let level: Vec<usize> = (0..surface.len())
            .filter(|&x| surface[x] <= highest + 30.0)
            .collect();
        let top = (
            level.first().copied().unwrap_or(0) as f64,
            level.last().copied().unwrap_or(0) as f64,
        );
        Ok(Ground { surface, top })
    }

    /// The ground's y at `x`.
    pub fn at(&self, x: f64) -> f64 {
        let i = x.round();
        if i < 0.0 || i as usize >= self.surface.len() {
            return FLOOR;
        }
        self.surface[i as usize]
    }

    /// The highest ground (least y) under `from` to `to`.
    pub fn under(&self, from: f64, to: f64) -> f64 {
        let (a, b) = (from.floor().max(0.0) as usize, to.ceil().max(0.0) as usize);
        (a..=b).map(|x| self.at(x as f64)).fold(FLOOR, f64::min)
    }
}

/// The wanderer: its box, velocity, footing, facing, and its rig's clip player.
pub struct Hero {
    pub pos: (f64, f64),
    pub vel: (f64, f64),
    pub on_ground: bool,
    /// Its box among the engine's solids, and its moves (`movement`).
    pub body: Body,
    /// 1 facing right, −1 left.
    pub facing: f64,
    /// Where it is in its stride (`figure::advance`, from the distance it covers).
    phase: f64,
    /// Its acceleration along its facing this step (−1 to 1), and that eased for the lean.
    urge: f64,
    eased_urge: f64,
    /// How far into its stride it is (0 standing, 1 walking).
    walking: f64,
    /// Seconds since it left the ground, while airborne.
    airborne: Option<f64>,
    /// What is left of a landing's squash (1 at touchdown, 0 done).
    landing: f64,
    /// How far below its box the wanderer is drawn, eased: on a slope the box rests on the
    /// uphill ground under its width, and the figure is settled onto the ground under its middle
    /// so it walks on the slope rather than hovering up it.
    settle: f64,
    pose: Pose,
}

impl Hero {
    /// The ground point under the wanderer: its rig's root.
    pub fn feet(&self) -> (f64, f64) {
        (self.pos.0 + HERO_SIZE.0 * 0.5, self.pos.1 + HERO_SIZE.1)
    }

    /// Where its figure stands: its feet, settled onto the ground under its middle.
    pub fn drawn_feet(&self) -> (f64, f64) {
        let (x, y) = self.feet();
        (x, y + self.settle)
    }

    pub fn center(&self) -> (f64, f64) {
        (
            self.pos.0 + HERO_SIZE.0 * 0.5,
            self.pos.1 + HERO_SIZE.1 * 0.5,
        )
    }
}

/// The thorn-beetle on the ledge: where it is, which way it faces, and its clips' times.
pub struct Beetle {
    /// Its root's x (the ground under its body).
    pub x: f64,
    /// 1 facing right, −1 left.
    pub facing: f64,
    /// Seconds into its patrol clip (it keeps its phase through a turn).
    patrol: f64,
    /// Seconds into a turn, while it turns.
    turning: Option<f64>,
    /// Its health, stun and push (the engine's combat kit, track H), its responses from its file.
    pub vitals: Vitals,
}

impl Beetle {
    fn new(ground: &Ground, vitals: Vitals) -> Beetle {
        Beetle {
            x: ground.top.0 + (ground.top.1 - ground.top.0) * 0.6,
            facing: -1.0,
            patrol: 0.0,
            turning: None,
            vitals,
        }
    }

    /// Its body's box (top-left, size) standing on `ground`: the shell and belly, not the thorns'
    /// tips or the legs.
    pub fn body(&self, ground: &Ground) -> ((f64, f64), (f64, f64)) {
        (
            (
                self.x - BEETLE_BOX.0 * 0.5,
                ground.at(self.x) - BEETLE_BOX.1 - BEETLE_LIFT,
            ),
            BEETLE_BOX,
        )
    }
}

/// The beetle's rig scale (about 150 long on screen), how much faster than written its patrol
/// plays (so it carries it 48 a second), how far in from the ledge's ends it turns, and its body's
/// box (width, height) and how far that sits above the ledge.
pub const BEETLE_SCALE: f64 = 0.16;
const BEETLE_RATE: f64 = 2.5;
const BEETLE_MARGIN: f64 = 140.0;
const BEETLE_BOX: (f64, f64) = (124.0, 66.0);
const BEETLE_LIFT: f64 = 14.0;
const BEETLE_LAYER: i32 = 30;

/// Lives: the lanterns the HUD shows. The wanderer's health is quarter lanterns, its hurt box (drawn
/// in 8 a side, so a graze isn't a hit) and safe time in `data/wanderer.combat.toml`; the beetle's
/// bite (a lantern, the hurt hop, the hit-stop) in `data/beetle.combat.toml` (the engine's track H).
pub const LIVES: u32 = 3;
/// Seconds from losing the last life to the restart.
const OVER_TIME: f64 = 1.2;

/// The game's combat layers.
pub fn combat_layers() -> Layers {
    Layers::new(&["wanderer", "creature"]).expect("two layers")
}

/// The beetle's and the wanderer's combat files, built in.
/// The beetle's combat file: `combat/beetle` in [`crate::data`].
pub fn beetle_combat() -> &'static str {
    crate::data::text("combat/beetle")
}
/// The wanderer's combat file: `combat/wanderer` in [`crate::data`].
pub fn wanderer_combat() -> &'static str {
    crate::data::text("combat/wanderer")
}

/// A figure's combat shapes from its file's `text`.
pub fn combat_shapes(text: &str) -> CombatShapes {
    CombatShapes::read(text, &combat_layers()).expect("a combat file reads")
}

/// A figure's vitals, whole, from its shapes' `[target]` and `[responses]`.
pub fn fresh_vitals(shapes: &CombatShapes) -> Vitals {
    Vitals::with_responses(
        shapes.target().expect("a combat file with a [target]"),
        shapes.responses().clone(),
    )
}

/// Quarter lanterns in a lantern.
const QUARTERS: u32 = 4;

/// What a flare does to a creature it reaches: the lantern's stun and push (`data/lantern.toml`),
/// no damage; a creature's responses decide what lands (the engine's track H).
pub fn flare_hit(t: &lantern::Tuning) -> HitEffect {
    HitEffect {
        stun: t.stun,
        push: (t.push, t.push_drag),
        ..HitEffect::default()
    }
}

/// The HUD's lantern icons: their size on screen and where the first sits.
const ICON_SCALE: f64 = 0.28;
const ICON_AT: (f64, f64) = (48.0, 40.0);

/// The ending (`DECISIONS.md`, 2026-11-15; without the giant since Nov 17's port step P4): standing
/// still within `NEAR_END` of the end wall for `STILL_FOR`, the lantern brightens over `BOW_TIME`
/// (the time the giant's bow took, kept for the lantern); from `NIGHT_START` night falls over
/// `NIGHT_TIME` (the playfield's ambient sinks to `NIGHT_AMBIENT` and a wash darkens the cards
/// behind it, while the lantern, the embers and the motes go on glowing), and from `FADE_START` the
/// screen fades to the night sky over `FADE_TIME`.
const NEAR_END: f64 = 160.0;
const STILL_FOR: f64 = 1.0;
const BOW_TIME: f64 = 1.5;
const NIGHT_START: f64 = 0.6;
const NIGHT_TIME: f64 = 3.0;
const NIGHT_AMBIENT: (f32, f32, f32) = (0.05, 0.06, 0.13);
/// The ferns' card in front, unlit at dusk (as painted), darkened this far by night.
const NIGHT_NEAR: (f32, f32, f32) = (0.2, 0.22, 0.34);
/// The night's wash over the cards: the front of the mid card's group (over its trunks and so
/// over every card behind it, behind the playfield); how dark it gets at most.
const NIGHT_LAYER: i32 = MID_LAYER + 29;
const NIGHT_WASH: f64 = 0.86;
const FADE_START: f64 = 5.5;
const FADE_TIME: f64 = 2.5;
/// The fade in after a start or a restart, and the fade's layer over everything.
const FADE_IN: f64 = 0.6;
const FADE_LAYER: i32 = 100;

/// The light (`docs/design/bar-test.md`, step 6): a dusky blue ambient over the playfield (the
/// backdrop's layers are left as painted), the lantern's warm light (brighter by `LANTERN_RISE`
/// as the ending begins), a faint amber at the beetle's thorns.
/// Radii and cores are world units (a light under a rig's bone is scaled by the rig, so [`light`]
/// divides it back out).
const AMBIENT: (f32, f32, f32) = (0.4, 0.42, 0.6);
const LANTERN: (f32, f32, f32) = (1.7, 1.0, 0.38);
const LANTERN_RADIUS: f64 = 520.0;
const LANTERN_CORE: f64 = 110.0;
const LANTERN_RISE: f64 = 1.4;
/// The lantern's flame (`lantern_flame`): soft glowing dots in its glass, lighting what is near
/// with the flicker of their own births and deaths (fire lights), this much of their summed colour.
const FLAME_LIGHT: f64 = 0.08;
const FLAME_RADIUS: f64 = 380.0;
/// The lantern drawn a little larger than the figure's hand would hold (a storybook lantern), so it
/// reads at the wanderer's size; and how much of the scene's light its painted glass takes: none (it is
/// lit from within, so it shows as painted, never bleached by its own light).
const LANTERN_SIZE: f64 = 1.35;
const LANTERN_LIT: f32 = 0.0;
/// The far leg's shade: the near leg's picture darkened and cooled, in shadow behind the body.
fn far_shade() -> Color {
    Color::linear(0.58, 0.6, 0.7, 1.0)
}
/// The far leg's parts.
const FAR_LEG: [&str; 3] = ["far-thigh", "far-shin", "far-foot"];
/// The lantern's embers (`lantern_embers`): a few sparks drifting up out of it and off on the
/// air, left behind where they rose as the wanderer walks on.
const EMBER_LAYER: i32 = MOTE_LAYER;
/// The lantern's glass in its part's bone (master pixels from the lantern's pivot).
const LANTERN_GLASS: (f64, f64) = (4.0, 73.0);
/// The beetle's thorn light, from its body's pivot.
const THORNS: (f64, f64) = (0.0, -230.0);
/// Drifting motes: their layer, just in front of the playfield's characters.
const MOTE_LAYER: i32 = 50;

/// What the vignette makes a sound of, for `crate::sound` to voice (`docs/design/bar-test.md`,
/// step 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// A foot strikes the ground.
    Step,
    Jump,
    Land,
    /// The beetle's foot, each tripod's step.
    Click,
    /// The beetle turning.
    Scrape,
    Hurt,
    /// The last life lost.
    Lose,
    /// The ending began: night falls, silently (the score and the bed fade into it).
    Nightfall,
    /// The vignette began again.
    Restart,
}

/// A sound heard this step: what, where along the world, and how strongly (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub sound: Sound,
    pub x: f64,
    pub strength: f64,
}

/// How near harm is for the score (`Run::danger`): full within `DANGER_NEAR` of the beetle's
/// body, none past `DANGER_FAR`.
const DANGER_NEAR: f64 = 220.0;
const DANGER_FAR: f64 = 700.0;
/// The beetle's patrol clip time between its feet's clicks (half its clip: one a tripod).
const CLICK_EVERY: f64 = 0.45;
/// The fall speed (pixels a second) that lands at full strength.
const HARD_LANDING: f64 = 1400.0;

/// The wanderer: its state, the movement's tuning and the powers it has, and its rig (port step
/// P2: a component on its entity in the ECS world, `crate::world`).
pub struct Wanderer {
    pub hero: Hero,
    pub tuning: Tuning,
    pub powers: Powers,
    pub skeleton: Skeleton,
    /// Its clothes in motion.
    pub clothes: Clothes,
    pub rig: RigNodes,
    /// Its hurt box and safe time (`data/wanderer.combat.toml`), and its health in quarter lanterns
    /// (the engine's track H).
    pub combat: CombatShapes,
    pub vitals: Vitals,
}

/// What the wanderer's movement gave this step (port step P2), for the rest of the step: its
/// events, how it was steered across, and whether it was on the ground before.
pub struct Moved {
    pub events: Vec<Event>,
    pub run: f64,
    pub was_on_ground: bool,
}

/// The thorn-beetle: its state, and its rig with its skeleton and clips (port step P3: a
/// component on its entity in the ECS world, `crate::world`).
pub struct ThornBeetle {
    pub beetle: Beetle,
    pub skeleton: Skeleton,
    pub clips: [BoneClip; 3],
    pub rig: RigNodes,
    /// Its hit and hurt shapes, bite and responses (`data/beetle.combat.toml`; the engine's track H).
    pub combat: CombatShapes,
}

/// What the first part of the step's finish leaves for the part after the beetle's step (port
/// step P3): how the wanderer was steered across, whether it was on the ground before it moved,
/// and how fast it was falling when it came down.
pub struct Halfway {
    pub run: f64,
    pub was_on_ground: bool,
    pub fell: f64,
}

/// What is drawn (port step P7: a resource of the ECS world): the scene, the camera, the
/// characters' rims and shadows, the HUD's icons, the fade and the night's wash, the scenery's
/// cards and the sparks still flying.
pub struct Stage {
    pub scene: Scene,
    pub camera: Camera,
    /// The characters' rims and shadows: copies of each rig behind it (the wanderer's, the
    /// beetle's).
    rims: [RigNodes; 2],
    /// The rims' sprites: unlit at dusk, taking the light as night falls (so they sink into the
    /// dark but for what the lantern lights).
    rim_sprites: Vec<NodeId>,
    shadows: [RigNodes; 2],
    /// The lantern icons, one a life.
    icons: Vec<NodeId>,
    /// The full-screen fade.
    fade: NodeId,
    /// The night's wash over the cards in the ending, and how far night had fallen when the
    /// playfield's ambient was last set.
    night_wash: NodeId,
    lit_night: f64,
    /// The scenery standing on the cards, folding up into view.
    cards: Vec<Card>,
    /// Sparks from a hit, and the scene time they are gone.
    sparks: Vec<(NodeId, f64)>,
}

/// How the run stands (port step P7: a resource of the ECS world): the lives, the clocks, the
/// safe time, the loss, the ending.
#[derive(Clone, Debug)]
pub struct Run {
    pub lives: u32,
    /// The scaled clock: a hit's hit-stop slows the world.
    clock: ScaledClock,
    /// Seconds since the last life was lost, until the restart.
    over: Option<f64>,
    /// Seconds the wanderer has stood still near the end wall.
    near: f64,
    /// Seconds since the ending began.
    pub ending: Option<f64>,
    /// Seconds since the start or the last restart.
    since: f64,
    /// Seconds played (real time).
    pub time: f64,
}

impl Run {
    /// How near the wanderer is to harm, 0 to 1, for the score: by its distance from the beetle's
    /// body, none in the ending or once lost.
    pub fn danger(&self, ground: &Ground, w: &Wanderer, tb: &ThornBeetle) -> f32 {
        if self.ending.is_some() || self.over.is_some() {
            return 0.0;
        }
        let (body, size) = tb.beetle.body(ground);
        let c = w.hero.center();
        let (dx, dy) = (c.0 - (body.0 + size.0 * 0.5), c.1 - (body.1 + size.1 * 0.5));
        let d = (dx * dx + dy * dy).sqrt();
        let near = (1.0 - (d - DANGER_NEAR) / (DANGER_FAR - DANGER_NEAR)).clamp(0.0, 1.0);
        near as f32
    }

    /// How far the lantern has brightened in the ending, 0 to 1, over `BOW_TIME`.
    pub fn bow(&self) -> f64 {
        self.ending.map_or(0.0, |e| ramp(e / BOW_TIME))
    }

    /// How far night has fallen in the ending, 0 to 1.
    pub fn night(&self) -> f64 {
        self.ending
            .map_or(0.0, |ending| ramp((ending - NIGHT_START) / NIGHT_TIME))
    }

    /// How dark the fade is: in from the night sky at a start, out to it as the last life goes
    /// or as the ending finishes.
    pub fn fade(&self) -> f64 {
        if let Some(ending) = self.ending {
            ramp((ending - FADE_START) / FADE_TIME)
        } else if let Some(over) = self.over {
            ramp(over / OVER_TIME)
        } else {
            1.0 - ramp(self.since / FADE_IN)
        }
    }
}

/// What was heard this step (port step P7: a resource of the ECS world, for the sound).
#[derive(Clone, Debug, Default)]
pub struct Sounds(pub Vec<Heard>);

/// One system's view of the world's resources while it runs the game's rules (port step P7):
/// the stage, the run, what is heard and the ground, borrowed for one call. The vignette's old
/// methods are its methods.
pub struct Ctx<'a> {
    pub stage: &'a mut Stage,
    pub run: &'a mut Run,
    pub heard: &'a mut Vec<Heard>,
    pub ground: &'a Ground,
}

/// Everything the game is made of, as built (port step P7): the resources and the components.
pub struct Built {
    pub stage: Stage,
    pub run: Run,
    pub ground: Ground,
    pub heard: Vec<Heard>,
    pub wanderer: Wanderer,
    pub beetle: ThornBeetle,
    pub pieces: Pieces,
}

/// A light-sealed door's nodes: its card and shadow, its seal's light, and the seal's glow
/// while it is sealed.
#[derive(Clone, Copy, Debug)]
pub struct DoorNodes {
    card: NodeId,
    shadow: NodeId,
    light: NodeId,
    glow: Option<NodeId>,
}

/// The lantern (port step P5: a component on its own entity in the ECS world): the flare, its
/// tuning, where its glass was last placed (the flare and the glow reach from there), whether the
/// paper power is learned, its light and its embers (an emitter at its glass in the world).
#[derive(Clone, Debug)]
pub struct Lamp {
    pub lamp: Lantern,
    pub tuning: lantern::Tuning,
    pub glass: (f64, f64),
    pub paper: bool,
    pub light: NodeId,
    pub embers: NodeId,
}

/// A piece of folding paper (port step P5: a component on its own entity, beside its solid
/// box, `engine_glue::SolidBody`): its place among the folds, its state, its card and shadow, and
/// whether it blocks the way.
#[derive(Clone, Debug)]
pub struct PaperFold {
    pub index: usize,
    pub fold: Fold,
    pub card: NodeId,
    pub shadow: NodeId,
    pub blocking: bool,
}

/// A light-sealed door (port step P5: a component on its own entity, beside its solid box): its
/// place among the doors, its state, its nodes, and whether it blocks the way.
#[derive(Clone, Debug)]
pub struct SealedDoor {
    pub index: usize,
    pub door: Door,
    pub nodes: DoorNodes,
    pub blocking: bool,
}

/// The lantern, the folds and the doors, in their order, as one step's systems take them from
/// their entities and give them back (port step P5).
#[derive(Clone, Debug)]
pub struct Pieces {
    pub lamp: Lamp,
    pub folds: Vec<PaperFold>,
    pub doors: Vec<SealedDoor>,
}

/// A piece's solid box: its rectangle rounded to whole units, as the level's solids took it.
pub fn piece_box(r: lantern::Rect) -> Aabb {
    Aabb::new(
        IVec2::new(r.x.round() as i32, r.y.round() as i32),
        IVec2::new(r.w.round() as i32, r.h.round() as i32),
    )
}

/// The paper's layer on the playfield (behind the wanderer, in front of the beetle), and the
/// doors'.
const FOLD_LAYER: i32 = 34;
const DOOR_LAYER: i32 = 36;
/// The seal's light: a cool gold, pulsing.
const SEAL_LIGHT: (f32, f32, f32) = (1.1, 0.95, 0.55);
/// How bright the lantern burns just spent (of its full light), and how much brighter and
/// wider the flare's moment flashes it, over `FLARE_FLASH` seconds.
const SPENT_LIGHT: f64 = 0.35;
const FLARE_BRIGHT: f64 = 2.2;
const FLARE_WIDE: f64 = 0.6;
const FLARE_FLASH: f64 = 0.3;

/// The room's ceiling's underside: just above the top of the view (the camera never shows above
/// y 0).
pub const CEILING: f64 = -150.0;

/// Where the wanderer starts: a little in from the left, on the floor.
pub const START: (f64, f64) = (240.0, FLOOR - HERO_SIZE.1);

/// The camera's rig: a window and push zone along x with a spring, the level's bounds.
fn camera_rig() -> CameraRig {
    CameraRig {
        x: AxisRig {
            window: 120.0,
            push_zone: 40.0,
            smoothing: Smoothing::Spring { omega: 6.0 },
            ..AxisRig::default()
        },
        y: AxisRig {
            window: 200.0,
            one_sided: OneSided::Both,
            platform_snap: true,
            smoothing: Smoothing::Lerp {
                remaining_after_1s: 0.02,
            },
            ..AxisRig::default()
        },
        bounds: Some(Bounds {
            min: (-MARGIN, 0.0),
            max: (WIDTH, VIEW.1),
        }),
        ..CameraRig::default()
    }
}

/// The camera on `center`, `DISTANCE` in front of the playfield.
fn new_camera(center: (f64, f64)) -> Camera {
    let mut camera = Camera::new(camera_rig(), center);
    camera.distance = Some(DISTANCE);
    camera
}

fn hero_at_start(skeleton: &Skeleton) -> Hero {
    Hero {
        pos: START,
        vel: (0.0, 0.0),
        on_ground: true,
        body: Body::new(START, HERO_SIZE),
        facing: 1.0,
        phase: 0.0,
        urge: 0.0,
        eased_urge: 0.0,
        walking: 0.0,
        airborne: None,
        landing: 0.0,
        settle: 0.0,
        pose: skeleton.setup_pose(),
    }
}

/// The game built, with every power on when `LANTERNFOLD_MOVES=all`.
pub fn build_default() -> Built {
    build(trying())
}

/// The game built (port step P7: its resources and components for the ECS world), with every
/// power on and the first room's try-out pieces when `tryout`.
pub fn build(tryout: bool) -> Built {
    {
        let mut scene = Scene::new();
        let cards = backdrop(&mut scene);
        book(&mut scene);
        let w_skeleton = figure::RIG.skeleton();
        let w_rig = add_rig(
            &mut scene,
            Pass::World,
            None,
            HERO_LAYER,
            Transform::IDENTITY,
            &w_skeleton,
        );
        let mut w_skin = figure::RIG.skin();
        for entry in &mut w_skin.entries {
            if let Visual::Sprite(sprite) = &mut entry.visual
                && FAR_LEG.contains(&entry.name.as_str())
            {
                sprite.tint = far_shade();
            }
        }
        let w_slots = add_slots(&mut scene, &w_rig, &figure::RIG.slots(), &[&w_skin]);
        for (name, node, _) in w_slots.slots.iter().flatten() {
            if name == "lantern" {
                scene.set_lit(*node, LANTERN_LIT);
            }
        }
        let b_skeleton = thorn_beetle::RIG.skeleton();
        let b_rig = add_rig(
            &mut scene,
            Pass::World,
            None,
            BEETLE_LAYER,
            Transform::IDENTITY,
            &b_skeleton,
        );
        add_slots(
            &mut scene,
            &b_rig,
            &thorn_beetle::RIG.slots(),
            &[&thorn_beetle::RIG.skin()],
        );
        let icons = (0..LIVES).map(|i| add_icon(&mut scene, i)).collect();
        // A copy of a rig behind it in `skin`: its rim (unlit, a muted cream) or its shadow.
        let copy = |scene: &mut Scene,
                    skeleton: &Skeleton,
                    slots: &[Slot],
                    skin: &Skin,
                    layer: i32,
                    lit: bool| {
            let nodes = add_rig(
                scene,
                Pass::World,
                None,
                layer,
                Transform::IDENTITY,
                skeleton,
            );
            let sprites = add_slots(scene, &nodes, slots, &[skin]);
            let drawn: Vec<NodeId> = sprites.slots.iter().flatten().map(|s| s.1).collect();
            if !lit {
                for node in &drawn {
                    scene.set_lit(*node, 0.0);
                }
            }
            (nodes, drawn)
        };
        let rigs: [(&Rig, &Skeleton, i32); 2] = [
            (&figure::RIG, &w_skeleton, HERO_LAYER),
            (&thorn_beetle::RIG, &b_skeleton, BEETLE_LAYER),
        ];
        let rim_copies = rigs.map(|(rig, skeleton, layer)| {
            let skin = rig.rim_skin(rim_tint());
            copy(&mut scene, skeleton, &rig.slots(), &skin, layer - 1, false)
        });
        let rim_sprites: Vec<NodeId> = rim_copies.iter().flat_map(|c| c.1.clone()).collect();
        let rims = rim_copies.map(|c| c.0);
        let shadows = rigs.map(|(rig, skeleton, layer)| {
            let skin = rig.shadow_skin(shadow_tint());
            copy(&mut scene, skeleton, &rig.slots(), &skin, layer - 2, true).0
        });
        let fade = scene.add(
            Pass::Screen,
            None,
            FADE_LAYER,
            fade_visual(1.0),
            Transform::IDENTITY,
        );
        let night_wash = scene.add(
            Pass::World,
            None,
            NIGHT_LAYER,
            night_visual(0.0),
            Transform::at(-MARGIN - 3000.0, -1200.0),
        );
        scene.set_lit(night_wash, 0.0);
        scene.set_visible(night_wash, false);
        let lantern_bone = w_rig.bones[figure::RIG.index("lantern")];
        let lantern = light(
            &mut scene,
            lantern_bone,
            HERO_LAYER,
            LANTERN_GLASS,
            lantern_light(0.0),
        );
        scene.add(
            Pass::World,
            Some(lantern_bone),
            HERO_LAYER + 1,
            Visual::Particles(lantern_flame()),
            Transform::at(LANTERN_GLASS.0, LANTERN_GLASS.1),
        );
        scene.add(
            Pass::World,
            Some(lantern_bone),
            HERO_LAYER + 1,
            Visual::Particles(lantern_haze()),
            Transform::at(LANTERN_GLASS.0, LANTERN_GLASS.1),
        );
        let embers = scene.add(
            Pass::World,
            None,
            EMBER_LAYER,
            Visual::Particles(lantern_embers()),
            Transform::IDENTITY,
        );
        light(
            &mut scene,
            b_rig.bones[thorn_beetle::RIG.index("body")],
            BEETLE_LAYER,
            THORNS,
            PointLight::new(Color::linear(1.0, 0.5, 0.15, 1.0), 140.0, 50.0),
        );
        motes(&mut scene);
        set_atmosphere(&mut scene);
        let (folds, doors) = if tryout {
            paper::tryout(FLOOR, CEILING)
        } else {
            (Vec::new(), Vec::new())
        };
        let fold_nodes: Vec<(NodeId, NodeId)> = folds
            .iter()
            .enumerate()
            .map(|(i, f)| {
                add_piece(
                    &mut scene,
                    FOLD_LAYER,
                    tex(&format!("card/fold-{i}")),
                    f.rect,
                )
            })
            .collect();
        let door_nodes: Vec<DoorNodes> = doors
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let (card, shadow) = add_piece(
                    &mut scene,
                    DOOR_LAYER,
                    tex(&format!("card/door-{i}")),
                    d.rect,
                );
                let light = scene.add(
                    Pass::World,
                    None,
                    DOOR_LAYER,
                    Visual::Light(Light::Point(seal_light(0.0, 1.0))),
                    Transform::at(d.seal.0, d.seal.1),
                );
                let glow = engine_render::spectacle::magic(
                    &mut scene,
                    Place::world(d.seal, DOOR_LAYER + 1),
                    &engine_render::spectacle::Magic {
                        color: Color::linear(1.6, 1.2, 0.5, 1.0),
                        radius: 9.0,
                        trail: 0.0,
                        ..engine_render::spectacle::Magic::default()
                    },
                );
                DoorNodes {
                    card,
                    shadow,
                    light,
                    glow: Some(glow.nodes[0]),
                }
            })
            .collect();
        let hero = hero_at_start(&w_skeleton);
        let (w_combat, b_combat) = (
            combat_shapes(wanderer_combat()),
            combat_shapes(beetle_combat()),
        );
        let camera = new_camera(hero.center());
        let mut wanderer = Wanderer {
            hero,
            tuning: movement::tuning(),
            powers: if tryout {
                Powers::ALL
            } else {
                Powers::default()
            },
            clothes: Clothes::new(&w_skeleton, HERO_SCALE),
            skeleton: w_skeleton,
            rig: w_rig,
            vitals: fresh_vitals(&w_combat),
            combat: w_combat,
        };
        let mut beetle = ThornBeetle {
            beetle: Beetle::new(
                &Ground::new().expect("the mound's picture decodes"),
                fresh_vitals(&b_combat),
            ),
            clips: thorn_beetle::bone_clips(),
            skeleton: b_skeleton,
            rig: b_rig,
            combat: b_combat,
        };
        let mut stage = Stage {
            scene,
            camera,
            rims,
            rim_sprites,
            shadows,
            icons,
            fade,
            night_wash,
            lit_night: 0.0,
            cards,
            sparks: Vec::new(),
        };
        let mut run = Run {
            lives: LIVES,
            clock: ScaledClock::new(),
            over: None,
            near: 0.0,
            ending: None,
            since: 0.0,
            time: 0.0,
        };
        let ground = Ground::new().expect("the mound's picture decodes");
        let mut heard = Vec::new();
        let mut pieces = Pieces {
            lamp: Lamp {
                lamp: Lantern::default(),
                tuning: lantern::tuning(),
                glass: START,
                paper: tryout,
                light: lantern,
                embers,
            },
            folds: folds
                .into_iter()
                .zip(fold_nodes)
                .enumerate()
                .map(|(index, (fold, (card, shadow)))| PaperFold {
                    index,
                    fold,
                    card,
                    shadow,
                    blocking: false,
                })
                .collect(),
            doors: doors
                .into_iter()
                .zip(door_nodes)
                .enumerate()
                .map(|(index, (door, nodes))| SealedDoor {
                    index,
                    door,
                    nodes,
                    blocking: false,
                })
                .collect(),
        };
        Ctx {
            stage: &mut stage,
            run: &mut run,
            heard: &mut heard,
            ground: &ground,
        }
        .restart(&mut wanderer, &mut beetle, &mut pieces);
        Built {
            stage,
            run,
            ground,
            heard,
            wanderer,
            beetle,
            pieces,
        }
    }
}

impl Ctx<'_> {
    /// Back to the start: the wanderer on the floor at the left with every life, the beetle on its
    /// ledge, the camera on the wanderer; everything placed without blending (a cut).
    pub fn restart(&mut self, w: &mut Wanderer, tb: &mut ThornBeetle, pc: &mut Pieces) {
        w.hero = hero_at_start(&w.skeleton);
        w.clothes.reset();
        tb.beetle = Beetle::new(self.ground, fresh_vitals(&tb.combat));
        w.vitals = fresh_vitals(&w.combat);
        self.run.lives = LIVES;
        self.run.clock = ScaledClock::new();
        self.run.over = None;
        self.run.near = 0.0;
        self.run.ending = None;
        self.run.since = 0.0;
        pc.lamp.lamp = Lantern::default();
        for piece in &mut pc.folds {
            piece.fold = Fold::new(piece.fold.rect, piece.fold.kind);
        }
        for piece in &mut pc.doors {
            let (door, nodes) = (&mut piece.door, &mut piece.nodes);
            *door = Door::new(door.rect, door.seal);
            if nodes.glow.is_none() {
                let glow = engine_render::spectacle::magic(
                    &mut self.stage.scene,
                    Place::world(door.seal, DOOR_LAYER + 1),
                    &engine_render::spectacle::Magic {
                        color: Color::linear(1.6, 1.2, 0.5, 1.0),
                        radius: 9.0,
                        trail: 0.0,
                        ..engine_render::spectacle::Magic::default()
                    },
                );
                nodes.glow = Some(glow.nodes[0]);
            }
        }
        // What blocks the way is left as it was (the pieces' solid boxes, as the rebuild kept
        // them before port step P5): the lantern's next step finds it again.
        self.heard.push(Heard {
            sound: Sound::Restart,
            x: START.0,
            strength: 1.0,
        });
        for (node, _) in self.stage.sparks.drain(..) {
            self.stage.scene.remove(node);
        }
        self.stage.camera = new_camera(w.hero.center());
        self.stage
            .scene
            .teleport_view(View::from_camera(&self.stage.camera));
        self.place(w, tb, pc, true);
    }

    /// A fixed step's start (port step P2, the `begin` system): the clocks, and the restart once
    /// the last life has been lost long enough. The step's scaled seconds and whether the game
    /// is being played; none when it restarted, which ends the step.
    pub fn begin_step(
        &mut self,
        w: &mut Wanderer,
        tb: &mut ThornBeetle,
        pc: &mut Pieces,
    ) -> Option<(f64, bool)> {
        self.heard.clear();
        self.run.time += STEP;
        self.run.since += STEP;
        if let Some(ending) = &mut self.run.ending {
            *ending += STEP;
        }
        // Scaled seconds: a hit's hit-stop slows everything but the clock itself.
        let dt = self.run.clock.advance(STEP);
        if let Some(over) = &mut self.run.over {
            *over += STEP;
            if *over >= OVER_TIME {
                self.restart(w, tb, pc);
                return None;
            }
        }
        Some((dt, self.run.over.is_none() && self.run.ending.is_none()))
    }

    /// The wanderer's movement (port step P2, the `move_wanderer` system): steered by `input`
    /// while `playing`, against the level's `solids`, over `dt` scaled seconds.
    pub fn move_wanderer(
        w: &mut Wanderer,
        solids: &engine_physics::Solids,
        input: &InputFrame<Action>,
        dt: f64,
        playing: bool,
    ) -> Moved {
        let held = |action| playing && input.held(action);
        let run =
            f64::from(u8::from(held(Action::Right))) - f64::from(u8::from(held(Action::Left)));
        let jump = playing && input.presses(Action::Jump) > 0;
        let was_on_ground = w.hero.on_ground;
        let controls = Controls {
            run,
            jump_pressed: jump,
            jump_held: held(Action::Jump),
            dash_pressed: playing && input.presses(Action::Dash) > 0,
            climb: 0.0,
        };
        let hero = &mut w.hero;
        let before = hero.vel.0;
        let events = hero.body.step(&controls, w.powers, &w.tuning, solids, dt);
        hero.pos = hero.body.pos();
        hero.vel = hero.body.vel;
        hero.on_ground = hero.body.on_ground;
        hero.facing = hero.body.facing;
        hero.urge = ((hero.vel.0.abs() - before.abs()) / (ACCELERATION * dt)).clamp(-1.0, 1.0);
        Moved {
            events,
            run,
            was_on_ground,
        }
    }

    /// The step after the wanderer moved, up to the beetle's step (port steps P2 and P3, the
    /// `finish_before_beetle` system): its sounds and bursts, its settling on a slope, the
    /// lantern.
    // The step's parts are passed in one by one while the port moves them out (P7 folds them).
    #[allow(clippy::too_many_arguments)]
    pub fn finish_before_beetle(
        &mut self,
        w: &mut Wanderer,
        tb: &mut ThornBeetle,
        pc: &mut Pieces,
        input: &InputFrame<Action>,
        dt: f64,
        playing: bool,
        moved: Moved,
    ) -> Halfway {
        let Moved {
            events,
            run,
            was_on_ground,
        } = moved;
        // How fast it was falling when it came down.
        let mut fell = 0.0;
        let feet = w.hero.feet();
        for event in events {
            let (sound, strength) = match event {
                Event::Jumped | Event::WallJumped(_) => (Sound::Jump, 1.0),
                Event::DoubleJumped => (Sound::Jump, 0.8),
                Event::Dashed => (Sound::Jump, 0.6),
                Event::Clung(_) => (Sound::Land, 0.3),
                Event::Landed(speed) => {
                    fell = speed;
                    continue;
                }
            };
            self.heard.push(Heard {
                sound,
                x: feet.0,
                strength,
            });
            // Paper wings at the feet for a double jump; a scatter behind a dash.
            let burst = match event {
                Event::DoubleJumped => Some((feet, 14, 240.0)),
                Event::Dashed => Some((
                    (
                        feet.0 - w.hero.facing * HERO_SIZE.0 * 0.5,
                        feet.1 - HERO_SIZE.1 * 0.5,
                    ),
                    10,
                    180.0,
                )),
                _ => None,
            };
            if let Some((at, sparks, speed)) = burst {
                let spent = impact(
                    &mut self.stage.scene,
                    Place::world(at, HERO_LAYER - 1),
                    self.run.time,
                    &Impact {
                        seed: (self.run.time * 1000.0) as u32,
                        sparks,
                        color: Color::linear(0.9, 0.86, 0.74, 1.0),
                        speed,
                        splat: false,
                        ..Impact::default()
                    },
                );
                if let Some(ends) = spent.ends {
                    self.stage.sparks.push((spent.nodes[0], ends));
                }
            }
        }
        {
            // Settled onto the ground under its middle while on a slope; eased, so a step
            // onto the slope doesn't jump.
            let hero = &mut w.hero;
            // Only on the floor and the mound: standing higher (on paper), the ground under its
            // middle is far below and it isn't settled.
            let (x, y) = hero.feet();
            let below = self.ground.at(x) - y;
            let want = if hero.on_ground && below <= SETTLE_MOST + 1.0 {
                below.clamp(0.0, SETTLE_MOST)
            } else {
                0.0
            };
            hero.settle += (want - hero.settle) * (dt * 18.0).min(1.0);
        }
        self.step_lantern(w, tb, pc, playing && input.presses(Action::Flare) > 0, dt);
        Halfway {
            run,
            was_on_ground,
            fell,
        }
    }

    /// The rest of a fixed step after the beetle's (port step P3, the `finish_after_beetle`
    /// system): a touch of it, the ending, the clips (the camera and the scene follow in P6's render systems).
    pub fn finish_after_beetle(
        &mut self,
        w: &mut Wanderer,
        tb: &mut ThornBeetle,
        dt: f64,
        playing: bool,
        halfway: Halfway,
    ) {
        let Halfway {
            run,
            was_on_ground,
            fell,
        } = halfway;
        // A touch of the beetle's thorns costs a lantern, outside the safe time; a stunned beetle
        // is harmless (the engine's combat kit, track H: the two figures' combat files).
        w.vitals.step(dt);
        let (body, size) = tb.beetle.body(self.ground);
        let at = |x: f64, y: f64| Transform::at(x, y).matrix();
        let no_bones = |_: &str| None;
        let thorns = tb
            .combat
            .pose(at(body.0, body.1), no_bones, None)
            .expect("the beetle's shapes need no bones");
        let hurt = w
            .combat
            .pose(at(w.hero.pos.0, w.hero.pos.1), no_bones, None)
            .expect("the wanderer's shapes need no bones");
        let bite = thorns
            .iter()
            .find(|hit| hurt.iter().any(|h| meets(hit, h)))
            .filter(|_| playing && !tb.beetle.vitals.harmless());
        let landed = bite.and_then(|hit| {
            let effect = hit.effect.unwrap_or_default();
            w.vitals
                .take_hit(&hit.name, &effect, tb.beetle.x, w.hero.center().0)
        });
        if let Some(outcome) = landed {
            self.run.lives = w.vitals.health().div_ceil(QUARTERS);
            if outcome.hitstop.0 > 0.0 {
                self.run
                    .clock
                    .hit_stop(outcome.hitstop.0, outcome.hitstop.1);
            }
            let x = w.hero.center().0;
            self.heard.push(Heard {
                sound: Sound::Hurt,
                x,
                strength: 1.0,
            });
            if self.run.lives == 0 {
                self.heard.push(Heard {
                    sound: Sound::Lose,
                    x,
                    strength: 1.0,
                });
            }
            // Amber sparks off the beetle's thorns where they met.
            let at = (
                (w.hero.center().0 + tb.beetle.x) * 0.5,
                body.1 + size.1 * 0.3,
            );
            let burst = impact(
                &mut self.stage.scene,
                Place::world(at, HERO_LAYER + 1),
                self.run.time,
                &Impact {
                    seed: 0xbee7_0000 + self.run.lives,
                    sparks: 18,
                    color: Color::linear(2.4, 1.2, 0.35, 1.0),
                    speed: 420.0,
                    splat: false,
                    ..Impact::default()
                },
            );
            if let Some(ends) = burst.ends {
                self.stage.sparks.push((burst.nodes[0], ends));
            }
            // The hurt hop: the bite's impulse (up is −y).
            w.hero.vel.1 = outcome.impulse.1;
            w.hero.body.vel.1 = outcome.impulse.1;
            w.hero.on_ground = false;
            if self.run.lives == 0 {
                self.run.over = Some(0.0);
            }
        }

        // The ending: standing still near the end wall.
        let near = w.hero.pos.0 + HERO_SIZE.0 >= END - NEAR_END;
        if playing && w.hero.on_ground && run == 0.0 && near {
            self.run.near += STEP;
            if self.run.near >= STILL_FOR {
                self.run.ending = Some(0.0);
                self.heard.push(Heard {
                    sound: Sound::Nightfall,
                    x: END,
                    strength: 1.0,
                });
            }
        } else {
            self.run.near = 0.0;
        }

        // The wanderer's figure: its stride driven by the distance it covers, easing in and out;
        // its time in the air; a landing's squash; then its clothes swung over the pose.
        {
            let hero = &mut w.hero;
            let pace =
                ((hero.vel.0.abs() - WALK_SPEED) / (w.tuning.run - WALK_SPEED)).clamp(0.0, 1.0);
            let before = hero.phase;
            hero.phase = figure::advance(hero.phase, (hero.vel.0 * dt).abs() / HERO_SCALE, pace);
            // A footfall as either foot's stance begins (the near foot's at phase 0, the far
            // foot's at a half), striding on the ground.
            let moved = (hero.phase - before).rem_euclid(1.0);
            let strikes = [0.0, 0.5]
                .iter()
                .any(|&at: &f64| moved > 0.0 && (at - before).rem_euclid(1.0) <= moved);
            if hero.on_ground && hero.walking > 0.3 && strikes {
                self.heard.push(Heard {
                    sound: Sound::Step,
                    x: hero.pos.0 + HERO_SIZE.0 * 0.5,
                    strength: 0.55 + 0.45 * pace,
                });
            }
            hero.eased_urge += (hero.urge - hero.eased_urge) * (dt * 8.0).min(1.0);
            let wants = if hero.on_ground {
                (hero.vel.0.abs() / WALK_SPEED).min(1.0)
            } else {
                hero.walking
            };
            hero.walking += (wants - hero.walking).clamp(-STRIDE_EASE * dt, STRIDE_EASE * dt);
            hero.airborne = if hero.on_ground {
                None
            } else {
                Some(hero.airborne.unwrap_or(0.0) + dt)
            };
            if hero.on_ground && !was_on_ground {
                hero.landing = 1.0;
                self.heard.push(Heard {
                    sound: Sound::Land,
                    x: hero.pos.0 + HERO_SIZE.0 * 0.5,
                    strength: (fell / HARD_LANDING).clamp(0.25, 1.0),
                });
            }
            hero.landing = (hero.landing - dt / LANDING).max(0.0);
            let squash = if hero.landing > 0.0 {
                engine_core::math::sin(std::f64::consts::PI * (1.0 - hero.landing))
            } else {
                0.0
            };
            let motion = Motion {
                phase: hero.phase,
                walking: hero.walking,
                pace,
                urge: hero.eased_urge,
                airborne: hero.airborne,
                rise: (hero.vel.1 / w.tuning.jump_speed()).clamp(-1.0, 1.0),
                cling: if hero.body.wall != 0.0 { 1.0 } else { 0.0 },
                dash: if hero.body.dashing > 0.0 { 1.0 } else { 0.0 },
                glide: if hero.body.gliding { 1.0 } else { 0.0 },
                landing: squash,
                time: self.run.time,
            };
            let mut pose = figure::pose(&w.skeleton, &motion);
            let feet = hero.drawn_feet();
            let mut root = Transform::at(feet.0, feet.1);
            root.scale = (HERO_SCALE * hero.facing, HERO_SCALE);
            w.clothes.step(
                &w.skeleton,
                &mut pose,
                root.matrix(),
                dt,
                breeze(self.run.time),
            );
            // The lantern, larger at its handle.
            pose.local[figure::RIG.index("lantern")].scale = (LANTERN_SIZE, LANTERN_SIZE);
            hero.pose = pose;
        }
    }

    /// The camera following the wanderer, and the scene's step, time and view (port step P6,
    /// the `follow_camera` system).
    pub fn follow_camera(&mut self, w: &Wanderer, dt: f64) {
        self.stage.camera.update(
            dt,
            &[Target {
                position: w.hero.center(),
                velocity: w.hero.vel,
                facing: w.hero.facing,
                grounded: w.hero.on_ground,
                ..Target::at(0.0, 0.0)
            }],
            VIEW,
        );
        self.stage.scene.begin_step();
        self.stage.scene.set_time(self.run.time);
        self.stage
            .scene
            .set_view(View::from_camera(&self.stage.camera));
    }

    /// The scene placed for this step (port step P6, the `place_scene` system): spent sparks
    /// gone, the lantern's light as its charge and flare make it, and every node placed.
    pub fn place_scene(&mut self, w: &mut Wanderer, tb: &mut ThornBeetle, pc: &mut Pieces) {
        let now = self.run.time;
        let scene = &mut self.stage.scene;
        self.stage.sparks.retain(|&(node, ends)| {
            let spent = now > ends;
            if spent {
                scene.remove(node);
            }
            !spent
        });
        let point = drawn_lantern(self.run.bow(), &pc.lamp.lamp);
        self.stage
            .scene
            .set_visual(pc.lamp.light, Visual::Light(Light::Point(point)));
        self.place(w, tb, pc, false);
    }

    /// The lantern's step: a flare if pressed and full (stunning the beetle and opening a seal it
    /// reaches, read from the peak flash's drawn light), its refill, the paper unfolding where the
    /// lantern's drawn light reaches (once the paper power is learned), the doors swinging open;
    /// and what blocks the way.
    fn step_lantern(
        &mut self,
        w: &mut Wanderer,
        tb: &mut ThornBeetle,
        pc: &mut Pieces,
        pressed: bool,
        dt: f64,
    ) {
        let t = pc.lamp.tuning;
        let at = pc.lamp.glass;
        if pressed && pc.lamp.lamp.flare() {
            let (node, ends) = paper::flare(
                &mut self.stage.scene,
                at,
                HERO_LAYER + 2,
                self.run.time,
                t.flare_radius,
                tex(RING),
            );
            self.stage.sparks.push((node, ends));
            self.heard.push(Heard {
                sound: Sound::Jump,
                x: at.0,
                strength: 0.7,
            });
            // What the flare reaches is read from the drawn flash at its peak (the engine's track
            // O step 3): the lantern's light set to it now, as this step draws it.
            let peak = drawn_lantern(self.run.bow(), &pc.lamp.lamp);
            self.stage
                .scene
                .set_visual(pc.lamp.light, Visual::Light(Light::Point(peak)));
            let probe = LightProbe::new(&self.stage.scene.frame(1.0, VIEW), &groups());
            let threshold = flare_threshold(&t);
            let reached =
                |layer, area| lantern_share(&probe.at(layer, area), pc.lamp.light) >= threshold;
            let (body, size) = tb.beetle.body(self.ground);
            let body = Rect {
                x: body.0,
                y: body.1,
                width: size.0,
                height: size.1,
            };
            if reached(BEETLE_LAYER, LightArea::Box(body)) {
                // The flare's stun and push, by the beetle's responses (the engine's track H).
                let landed = tb
                    .beetle
                    .vitals
                    .take_hit("flare", &flare_hit(&t), at.0, tb.beetle.x);
                if landed.is_some() && tb.beetle.vitals.stunned() {
                    tb.beetle.turning = None;
                }
            }
            let seals: Vec<bool> = pc
                .doors
                .iter()
                .map(|d| reached(DOOR_LAYER, LightArea::Point(seal_point(d.door.seal, at))))
                .collect();
            for (piece, reached) in pc.doors.iter_mut().zip(seals) {
                let (door, nodes) = (&mut piece.door, &mut piece.nodes);
                if door.flared(reached) {
                    if let Some(glow) = nodes.glow.take() {
                        self.stage.scene.remove(glow);
                    }
                    let (node, ends) = paper::flecks(
                        &mut self.stage.scene,
                        door.seal,
                        DOOR_LAYER + 1,
                        self.run.time,
                        16,
                    );
                    self.stage.sparks.push((node, ends));
                    self.heard.push(Heard {
                        sound: Sound::Land,
                        x: door.seal.0,
                        strength: 0.6,
                    });
                }
            }
        }
        if pc.lamp.lamp.step(&t, dt) {
            let (node, ends) =
                paper::glint(&mut self.stage.scene, at, HERO_LAYER + 2, self.run.time);
            self.stage.sparks.push((node, ends));
        }
        let hero = lantern::Rect::new(w.hero.pos.0, w.hero.pos.1, HERO_SIZE.0, HERO_SIZE.1);
        // Paper unfolds where the lantern's own drawn light on it is at least the glow's
        // threshold (the engine's track O step 3), once the paper power is learned.
        let lit: Vec<bool> = if pc.lamp.paper {
            let probe = LightProbe::new(&self.stage.scene.frame(1.0, VIEW), &groups());
            let threshold = glow_threshold(&t);
            pc.folds
                .iter()
                .map(|piece| {
                    let r = piece.fold.rect;
                    let fold = Rect {
                        x: r.x,
                        y: r.y,
                        width: r.w,
                        height: r.h,
                    };
                    let reading = probe.at(FOLD_LAYER, LightArea::Box(fold));
                    lantern_share(&reading, pc.lamp.light) >= threshold
                })
                .collect()
        } else {
            vec![false; pc.folds.len()]
        };
        for (piece, lit) in pc.folds.iter_mut().zip(lit) {
            let fold = &mut piece.fold;
            match fold.step(&t, lit, dt) {
                Folding::Opened => {
                    let top = (fold.rect.x + fold.rect.w * 0.5, fold.rect.y);
                    let (node, ends) =
                        paper::flecks(&mut self.stage.scene, top, FOLD_LAYER + 1, self.run.time, 8);
                    self.stage.sparks.push((node, ends));
                    self.heard.push(Heard {
                        sound: Sound::Land,
                        x: top.0,
                        strength: 0.35,
                    });
                }
                Folding::Closing => self.heard.push(Heard {
                    sound: Sound::Land,
                    x: fold.rect.x + fold.rect.w * 0.5,
                    strength: 0.2,
                }),
                Folding::Unfolding | Folding::Still => {}
            }
        }
        for piece in &mut pc.doors {
            piece.door.step(&t, dt);
        }
        // What blocks the way: unfolded paper and shut doors; a piece doesn't take hold while the
        // wanderer is inside its box (it waits until the wanderer is clear). Each piece's solid
        // box follows its `blocking` (port step P5: `engine_glue::sync_solids` at the next step's
        // start, where the solids were rebuilt before).
        for piece in &mut pc.folds {
            let solid = piece.fold.solid();
            piece.blocking = solid && (piece.blocking || !piece.fold.rect.overlaps(&hero));
        }
        for piece in &mut pc.doors {
            let solid = piece.door.solid();
            piece.blocking = solid && (piece.blocking || !piece.door.rect.overlaps(&hero));
        }
    }

    /// The beetle's step: along the ledge at its patrol speed, turning (in place, by its turn
    /// clip) at either end, then on the other way.
    pub fn step_beetle(&mut self, tb: &mut ThornBeetle, dt: f64) {
        let beetle = &mut tb.beetle;
        let was_stunned = beetle.vitals.stunned();
        let pushed = beetle.vitals.step(dt);
        if was_stunned {
            let (low, high) = (
                self.ground.top.0 + BEETLE_MARGIN,
                self.ground.top.1 - BEETLE_MARGIN,
            );
            beetle.x = (beetle.x + pushed).clamp(low, high);
            return;
        }
        let turn = thorn_beetle::CLIPS[thorn_beetle::TURN.0 as usize].1;
        if let Some(t) = &mut beetle.turning {
            *t += dt * BEETLE_RATE * 0.5;
            if *t >= turn {
                beetle.turning = None;
                beetle.facing = -beetle.facing;
            }
            return;
        }
        let was = beetle.patrol;
        beetle.patrol += dt * BEETLE_RATE;
        if (was / CLICK_EVERY).floor() != (beetle.patrol / CLICK_EVERY).floor() {
            self.heard.push(Heard {
                sound: Sound::Click,
                x: beetle.x,
                strength: 1.0,
            });
        }
        beetle.x += beetle.facing * thorn_beetle::PATROL_SPEED * BEETLE_SCALE * BEETLE_RATE * dt;
        let (low, high) = (
            self.ground.top.0 + BEETLE_MARGIN,
            self.ground.top.1 - BEETLE_MARGIN,
        );
        if (beetle.facing > 0.0 && beetle.x >= high) || (beetle.facing < 0.0 && beetle.x <= low) {
            beetle.x = beetle.x.clamp(low, high);
            beetle.turning = Some(0.0);
            self.heard.push(Heard {
                sound: Sound::Scrape,
                x: beetle.x,
                strength: 1.0,
            });
        }
    }

    /// Moves every moving thing's nodes to where the state has it: blended from the last step, or
    /// placed outright on a `cut`.
    fn place(&mut self, w: &mut Wanderer, tb: &mut ThornBeetle, pc: &mut Pieces, cut: bool) {
        let fade = self.run.fade();
        let night = self.run.night();
        let scene = &mut self.stage.scene;
        let set = |scene: &mut Scene, node, t| {
            if cut {
                scene.teleport(node, t);
            } else {
                scene.set_transform(node, t);
            }
        };
        // A rig and its rim and shadow copies posed together, the shadow fallen down and right.
        let pose_rig = |scene: &mut Scene, rigs: [&RigNodes; 3], root: Transform, pose: &Pose| {
            let mut fallen = root;
            fallen.translation.0 += FIGURE_SHADOW.0;
            fallen.translation.1 += FIGURE_SHADOW.1;
            for (rig, at) in rigs.into_iter().zip([root, root, fallen]) {
                set(scene, rig.root, at);
                for (node, local) in rig.bones.iter().zip(&pose.local) {
                    set(scene, *node, *local);
                }
            }
        };
        let feet = w.hero.drawn_feet();
        let mut root = Transform::at(feet.0, feet.1);
        root.scale = (HERO_SCALE * w.hero.facing, HERO_SCALE);
        let rigs = [&w.rig, &self.stage.rims[0], &self.stage.shadows[0]];
        pose_rig(scene, rigs, root, &w.hero.pose);
        // The embers rise from the lantern's glass, wherever the walk has swung it.
        let bones = w.skeleton.world(&w.hero.pose, root.matrix());
        let glass = bones[figure::RIG.index("lantern")].apply(LANTERN_GLASS);
        set(scene, pc.lamp.embers, Transform::at(glass.0, glass.1));
        pc.lamp.glass = glass;
        // Blinks five times a second of scaled time while safe.
        let shown = !w.vitals.safe() || {
            let safe = w.combat.target().map_or(0.0, |t| t.safe);
            ((safe - w.vitals.safe_left()) * 10.0).floor() as i64 % 2 == 0
        };
        scene.set_visible(w.rig.root, shown);
        scene.set_visible(self.stage.rims[0].root, shown);
        scene.set_visible(self.stage.shadows[0].root, shown);

        // The beetle folds up into view like the scenery, hinged at its feet.
        let cx = self.stage.camera.view_center().0;
        let beetle = &tb.beetle;
        let mut root = Transform::at(beetle.x, self.ground.at(beetle.x));
        root.scale = (
            BEETLE_SCALE * beetle.facing,
            BEETLE_SCALE * standing(beetle.x, BEETLE_HALF, cx),
        );
        if beetle.vitals.stunned() {
            // Reeling: tipped up on the side the light came from, trembling, settling as the stun wears off.
            let k = (beetle.vitals.stun_left() / pc.lamp.tuning.stun).clamp(0.0, 1.0);
            let tremble = engine_core::math::sin(self.run.time * 47.0) * 0.04 * k;
            root.rotation = beetle.vitals.push().signum() * 0.3 * k + tremble;
        }
        let pose = match beetle.turning {
            Some(t) => thorn_beetle::pose_at(&tb.skeleton, &tb.clips, thorn_beetle::TURN, t),
            None => thorn_beetle::pose_at(
                &tb.skeleton,
                &tb.clips,
                thorn_beetle::PATROL,
                beetle.patrol % thorn_beetle::CLIPS[thorn_beetle::PATROL.0 as usize].1,
            ),
        };
        pose_rig(
            scene,
            [&tb.rig, &self.stage.rims[1], &self.stage.shadows[1]],
            root,
            &pose,
        );
        for (i, icon) in self.stage.icons.iter().enumerate() {
            scene.set_visible(*icon, (i as u32) < self.run.lives);
        }
        scene.set_visual(self.stage.fade, fade_visual(fade));
        scene.set_visible(self.stage.fade, fade > 0.0);
        scene.set_visual(self.stage.night_wash, night_visual(night));
        scene.set_visible(self.stage.night_wash, night > 0.0);
        if night != self.stage.lit_night {
            set_ambient(scene, night);
            for node in &self.stage.rim_sprites {
                scene.set_lit(*node, night as f32);
            }
            self.stage.lit_night = night;
        }

        // The scenery folds up into view: each piece, hinged at its base, stands as it comes
        // `FOLD_BAND` in from either side of the screen (its own half width counted), and lies down
        // again as it leaves. Its shadow folds with it.
        for card in &self.stage.cards {
            if !card.folds {
                continue;
            }
            let x = VIEW.0 * 0.5 + (card.hinge.0 - cx) * card.card;
            let up = standing_at(x, card.half * card.card);
            let mut at = placed(card.hinge, card.scale, card.mirror);
            at.scale.1 *= up;
            set(scene, card.node, at);
            if let Some(shadow) = card.shadow {
                at.translation.0 += CARD_SHADOW.0 / card.card;
                at.translation.1 += CARD_SHADOW.1 / card.card;
                set(scene, shadow, at);
            }
        }

        // The paper: a step stands up from its foot, a bridge swings down from upright at its
        // hinge, each springing past and settling (`paper::pop`), trembling before it folds back.
        let t = &pc.lamp.tuning;
        for piece in &pc.folds {
            let (fold, node, shadow) = (&piece.fold, piece.card, piece.shadow);
            let r = fold.rect;
            let shown = paper::pop(fold.up);
            let tremble = if fold.trembling(t) {
                engine_core::math::sin(self.run.time * 52.0) * 0.025
            } else {
                0.0
            };
            let at = match fold.kind {
                Kind::Step => {
                    // Its card is drawn from its bottom-left corner.
                    let mut at = Transform::at(r.x, r.y + r.h);
                    at.scale = (1.0, shown.max(FOLD_FLAT));
                    at.rotation = tremble;
                    at
                }
                Kind::Bridge(side) => {
                    let side = f64::from(side);
                    let hinge = if side > 0.0 { r.x } else { r.x + r.w };
                    let mut at = Transform::at(hinge, r.y + r.h);
                    // Hinged at its right end, it is drawn mirrored, out to the left.
                    at.scale = (side, 1.0);
                    at.rotation = -side * std::f64::consts::FRAC_PI_2 * (1.0 - shown) + tremble;
                    at
                }
            };
            set(scene, node, at);
            let mut fallen = at;
            fallen.translation.0 += FIGURE_SHADOW.0;
            fallen.translation.1 += FIGURE_SHADOW.1;
            set(scene, shadow, fallen);
        }
        // A door swings open like a page, hinged at its left edge; its seal's light pulses while
        // sealed and fades as it opens.
        for piece in &pc.doors {
            let (door, nodes) = (&piece.door, &piece.nodes);
            let r = door.rect;
            let mut at = Transform::at(r.x, r.y + r.h);
            at.scale = (1.0 - 0.9 * ramp(door.open), 1.0);
            set(scene, nodes.card, at);
            let mut fallen = at;
            fallen.translation.0 += FIGURE_SHADOW.0;
            fallen.translation.1 += FIGURE_SHADOW.1;
            set(scene, nodes.shadow, fallen);
            let pulse = 0.8 + 0.2 * engine_core::math::sin(self.run.time * 2.6);
            scene.set_visual(
                nodes.light,
                Visual::Light(Light::Point(seal_light(door.open, pulse))),
            );
        }
    }
}

/// A seal's light, `open` (0 to 1) of the way open, at `pulse` of its brightness.
fn seal_light(open: f64, pulse: f64) -> PointLight {
    let k = ((1.0 - open) * pulse) as f32;
    PointLight::new(
        Color::linear(SEAL_LIGHT.0 * k, SEAL_LIGHT.1 * k, SEAL_LIGHT.2 * k, 1.0),
        170.0,
        30.0,
    )
}

/// A piece of paper's card and its shadow, on `layer`: `texture` is the card's, at a pixel a
/// world unit, `rect`'s size, drawn from its bottom-left (its hinge; `place` sets where and how
/// far up it stands).
fn add_piece(
    scene: &mut Scene,
    layer: i32,
    texture: TextureId,
    rect: lantern::Rect,
) -> (NodeId, NodeId) {
    let source = (0.0, 0.0, rect.w.round(), rect.h.round());
    let at = Transform::at(rect.x, rect.y + rect.h);
    let shadow = scene.add(
        Pass::World,
        None,
        layer - 1,
        sprite_tinted(texture, source, (0.0, 1.0), shadow_tint()),
        at,
    );
    let card = scene.add(
        Pass::World,
        None,
        layer,
        sprite(texture, source, (0.0, 1.0)),
        at,
    );
    (card, shadow)
}

/// The evening breeze on the wanderer's clothes, the most it blows (world units a second squared;
/// the clothes' gravity at the wanderer's scale is about 3,400).
const BREEZE: f64 = 900.0;

/// The breeze at `t` seconds: from the right (behind the wanderer as it sets out), gusting slowly
/// and never quite still, with a quick flutter over it that lifts the hem a little.
fn breeze(t: f64) -> (f64, f64) {
    use engine_core::math::sin;
    let gust = 0.55 + 0.45 * sin(t * 0.7) * sin(t * 0.31 + 1.3);
    let flutter = 0.3 * sin(t * 5.3) * sin(t * 2.9 + 0.5);
    (-BREEZE * (gust + flutter), -0.2 * BREEZE * flutter.abs())
}

/// The lantern's light, `rise` (0 to 1) of the way to its brightest in the ending.
fn lantern_light(rise: f64) -> PointLight {
    let k = (1.0 + (LANTERN_RISE - 1.0) * rise) as f32;
    PointLight::new(
        Color::linear(LANTERN.0 * k, LANTERN.1 * k, LANTERN.2 * k, 1.0),
        LANTERN_RADIUS * (1.0 + 0.4 * rise),
        LANTERN_CORE,
    )
}

/// The lantern's light as drawn: its light `bow` of the way to its ending's brightest, burning
/// by its charge (dim when spent) and flashing wider and brighter for a moment after a flare.
pub fn drawn_lantern(bow: f64, lamp: &Lantern) -> PointLight {
    let flash = lamp.since.map_or(0.0, |s| (1.0 - s / FLARE_FLASH).max(0.0));
    let burn = SPENT_LIGHT + (1.0 - SPENT_LIGHT) * ramp(lamp.charge);
    let mut point = lantern_light(bow);
    let k = (burn + FLARE_BRIGHT * flash) as f32;
    point.color = Color::linear(point.color.r * k, point.color.g * k, point.color.b * k, 1.0);
    point.radius *= (0.75 + 0.25 * burn) * (1.0 + FLARE_WIDE * flash);
    point
}

/// The luminance of `lamp`'s drawn light `distance` from it (the engine's light query reads the
/// same).
fn reach_of(lamp: &Lantern, distance: f64) -> f32 {
    let light = drawn_lantern(0.0, lamp);
    probe::luminance(point_light_sample(&light, (0.0, 0.0), 0.0, (distance, 0.0)).color)
}

/// The light that unfolds paper (the engine's track O step 3; `DECISIONS.md`, 2026-11-17): a
/// full lantern's at `glow_radius`, so a full lantern reaches as far as the radius and a spent
/// one less.
pub fn glow_threshold(t: &lantern::Tuning) -> f32 {
    reach_of(&Lantern::default(), t.glow_radius)
}

/// The light a flare reaches with (`DECISIONS.md`, 2026-11-17, "the flare's own threshold"): the
/// peak flash's at `flare_radius`.
pub fn flare_threshold(t: &lantern::Tuning) -> f32 {
    let peak = Lantern {
        charge: 0.0,
        since: Some(0.0),
    };
    reach_of(&peak, t.flare_radius)
}

/// The luminance of the lantern's own light (its light's `node`) in `reading`; none from other
/// lights.
pub fn lantern_share(reading: &LightReading, node: NodeId) -> f32 {
    reading
        .lights
        .iter()
        .find(|l| l.node == node)
        .map_or(0.0, |l| l.luminance)
}

/// The point of a seal (its centre `seal`, `SEAL_RADIUS` round) nearest `at`: where a flare from
/// `at` lights it most.
pub fn seal_point(seal: (f64, f64), at: (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (at.0 - seal.0, at.1 - seal.1);
    let d = engine_core::math::sqrt(dx * dx + dy * dy);
    if d <= lantern::SEAL_RADIUS {
        return at;
    }
    let k = lantern::SEAL_RADIUS / d;
    (seal.0 + dx * k, seal.1 + dy * k)
}

/// A point light under `bone` of a rig, on `layer`, at `at` in the bone's frame;
/// its radius and core in world units, whatever the rig's scale (the engine's track O step 1).
fn light(scene: &mut Scene, bone: NodeId, layer: i32, at: (f64, f64), light: PointLight) -> NodeId {
    scene.add(
        Pass::World,
        Some(bone),
        layer,
        Visual::Light(Light::Point(light)),
        Transform::at(at.0, at.1),
    )
}

/// The lantern's flame: small bright tongues welling up inside its glass and fading, drawn as
/// light (bloom gives the glass its glow), their fire lights flickering on what is near; the
/// painted lantern shows round them. In the lantern bone's space, so in master pixels (world units
/// over the lantern's scale).
fn lantern_flame() -> Emitter {
    let k = 1.0 / (HERO_SCALE * LANTERN_SIZE);
    let mut flame = Emitter::new(0x1a47_e2a0, 22.0, 0.4);
    flame.spawn = Spawn::Box {
        size: (1.5 * k, 1.5 * k),
    };
    flame.life_spread = 0.35;
    flame.velocity = (0.0, -4.0 * k);
    flame.spread = 0.4;
    flame.speed_spread = 0.6;
    flame.wobble = (0.6 * k, 2.3);
    flame.size = (8.0 * k, 3.0 * k);
    flame.color = (
        Color::linear(3.2, 1.7, 0.5, 0.9),
        Color::linear(0.3, 0.08, 0.0, 0.0),
    );
    flame.glow = true;
    flame.lights = Some(FireLights {
        count: 1,
        strength: FLAME_LIGHT,
        radius: FLAME_RADIUS,
    });
    flame
}

/// The lantern's haze: a few wide, very faint warm dots swelling at the glass and fading,
/// overlapping, so the air just round the lantern glows and gently breathes without hiding it. In
/// the lantern bone's space.
fn lantern_haze() -> Emitter {
    let k = 1.0 / (HERO_SCALE * LANTERN_SIZE);
    let mut haze = Emitter::new(0x1a47_e2a2, 2.5, 1.8);
    haze.life_spread = 0.3;
    haze.size = (40.0 * k, 70.0 * k);
    haze.color = (
        Color::linear(0.15, 0.08, 0.02, 0.0),
        Color::linear(0.0, 0.0, 0.0, 0.0),
    );
    haze.glow = true;
    haze
}

/// The lantern's embers: gold sparks rising out of it and wandering off on the air, fading to
/// amber, glowing dots like the forest's motes. Simulated in the world where the GPU can (left
/// behind where they rose as the wanderer walks on); elsewhere they rise with the lantern.
fn lantern_embers() -> Emitter {
    let mut embers = Emitter::new(0x1a47_e2a1, 4.5, 2.6);
    embers.spawn = Spawn::Box { size: (10.0, 8.0) };
    embers.life_spread = 0.4;
    embers.velocity = (0.0, -34.0);
    embers.spread = 0.8;
    embers.speed_spread = 0.5;
    embers.gravity = (0.0, -6.0);
    embers.drag = 0.5;
    embers.wobble = (10.0, 0.45);
    embers.size = (12.0, 5.0);
    embers.color = (
        Color::linear(2.4, 1.5, 0.5, 1.0),
        Color::linear(0.9, 0.35, 0.06, 0.0),
    );
    embers.glow = true;
    let mut air = Simulation::new(64);
    air.world_space = true;
    air.turbulence = (35.0, 90.0);
    embers.simulate = Some(air);
    embers
}

/// Glowing motes drifting low over the whole level, pale green, rising a little and swaying.
fn motes(scene: &mut Scene) {
    let mut motes = Emitter::new(0x6d07_e500, 60.0, 7.0);
    motes.spawn = Spawn::Box {
        size: (WIDTH, 440.0),
    };
    motes.life_spread = 0.4;
    motes.velocity = (0.0, -14.0);
    motes.spread = std::f64::consts::PI;
    motes.speed_spread = 0.7;
    motes.wobble = (16.0, 0.22);
    motes.size = (7.0, 3.0);
    motes.color = (
        Color::linear(0.35, 0.95, 0.45, 0.8),
        Color::linear(0.0, 0.0, 0.0, 0.0),
    );
    motes.glow = true;
    scene.add(
        Pass::World,
        None,
        MOTE_LAYER,
        Visual::Particles(motes),
        Transform::at(WIDTH * 0.5, 690.0),
    );
}

/// The scene's ambient light, fog, blur and bloom: the dusky ambient over the playfield's layers;
/// a blue fog thickening with each card's depth, and blur from depth, both nothing on the
/// playfield; bloom on what the lantern lights past white.
fn set_atmosphere(scene: &mut Scene) {
    set_ambient(scene, 0.0);
    let mist = Fog {
        color: Color::srgb8(62, 76, 148, 255),
        depths: (0.0, 3500.0),
        depth_amounts: (0.0, 0.6),
        desaturate: 0.2,
        ..Fog::NONE
    };
    let fogged = scene.set_fog(
        [FAR_LAYER, DISTANT_LAYER, MID_LAYER]
            .map(|layer| LayerRamp {
                layers: layer - 15..=layer + 15,
                near: mist,
                far: mist,
            })
            .to_vec(),
    );
    let blurred = scene.set_depth_blur(Some(DepthBlur {
        focus: 0.0,
        aperture: 4.0,
        max: 5.0,
    }));
    let bloomed = scene.set_bloom(Bloom::new(0.45, 1.0));
    for result in [fogged, blurred, bloomed] {
        if let Err(error) = result {
            eprintln!("lanternfold: {error}");
        }
    }
}

/// The playfield's ambient light, `night` (0 to 1) of the way from the dusk's to the night's.
fn set_ambient(scene: &mut Scene, night: f64) {
    let n = night as f32;
    let mix = |a: f32, b: f32| a + (b - a) * n;
    let ambient = Color::linear(
        mix(AMBIENT.0, NIGHT_AMBIENT.0),
        mix(AMBIENT.1, NIGHT_AMBIENT.1),
        mix(AMBIENT.2, NIGHT_AMBIENT.2),
        1.0,
    );
    // The ferns' card takes night as it falls; at dusk it is as painted.
    let near = Color::linear(
        mix(1.0, NIGHT_NEAR.0),
        mix(1.0, NIGHT_NEAR.1),
        mix(1.0, NIGHT_NEAR.2),
        1.0,
    );
    let mut ranges = vec![LayerRamp {
        layers: -50..=99,
        near: ambient,
        far: ambient,
    }];
    if night > 0.0 {
        ranges.push(LayerRamp {
            layers: NEAR_LAYER - 30..=NEAR_LAYER + 30,
            near,
            far: near,
        });
    }
    if let Err(error) = scene.set_lighting(ranges) {
        eprintln!("lanternfold: {error}");
    }
}

/// The night's wash over the cards: a deep night blue, `night` (0 to 1) of the way to
/// `NIGHT_WASH`, over the whole mid card and past it (in its units, at its scale).
fn night_visual(night: f64) -> Visual {
    Visual::Sprite(Sprite {
        texture: tex(WHITE),
        source: Rect {
            x: 1.0,
            y: 1.0,
            width: 2.0,
            height: 2.0,
        },
        size: (WIDTH + 2.0 * MARGIN + 7000.0, VIEW.1 + 2400.0),
        anchor: (0.0, 0.0),
        tint: Color::srgb8(
            5,
            12,
            36,
            (night.clamp(0.0, 1.0) * NIGHT_WASH * 255.0).round() as u8,
        ),
    })
}

/// The fade: the night sky's colour over the whole view at `amount` (0 clear, 1 opaque).
fn fade_visual(amount: f64) -> Visual {
    Visual::Sprite(Sprite {
        texture: tex(WHITE),
        source: Rect {
            x: 1.0,
            y: 1.0,
            width: 2.0,
            height: 2.0,
        },
        size: VIEW,
        anchor: (0.0, 0.0),
        tint: Color::srgb8(4, 11, 23, (amount.clamp(0.0, 1.0) * 255.0).round() as u8),
    })
}

/// A life's lantern icon on the screen: the wanderer's own lantern part, small, top-left.
fn add_icon(scene: &mut Scene, i: u32) -> NodeId {
    let (_, part) = figure::RIG.part("lantern");
    let (w, h) = (f64::from(part.crop.2), f64::from(part.crop.3));
    let mut at = Transform::at(ICON_AT.0 + f64::from(i) * w * ICON_SCALE * 1.4, ICON_AT.1);
    at.scale = (ICON_SCALE, ICON_SCALE);
    scene.add(
        Pass::Screen,
        None,
        0,
        Visual::Sprite(Sprite {
            texture: tex(&format!("figure/{}", part.id)),
            source: Rect {
                x: 0.0,
                y: 0.0,
                width: w,
                height: h,
            },
            size: (w, h),
            anchor: (0.0, 0.0),
            tint: Color::WHITE,
        }),
        at,
    )
}

/// The backdrop's pictures in ink and watercolour (`DECISIONS.md`, 2026-11-15, "everything
/// repainted in ink and watercolour" and "more varied scenery"): each a single piece, the builder's
/// picks. With each: its texture, the picture, and its opaque box in it (x0, y0, x1, y1).
struct Piece {
    /// Its art, under `art/`: its texture is named for it ([`piece_name`]).
    path: &'static str,
    png: &'static [u8],
    bbox: (f64, f64, f64, f64),
}

macro_rules! piece {
    ($n:expr, $file:literal, $bbox:expr) => {
        // (`$n`, once its texture's place, is kept to leave the lists as they were.)
        Piece {
            path: $file,
            png: art!($file),
            bbox: $bbox,
        }
    };
}

/// The sky, and the part of it painted (inside the paper's ragged border).
const SKY_PIECE: Piece = piece!(
    0,
    "masters/backdrop/bt-ink-sky-1.png",
    (100.0, 90.0, 1244.0, 660.0)
);
/// The far bands: their feet stand at the box's foot.
const FARS: [Piece; 2] = [
    piece!(
        1,
        "masters/backdrop/bt-ink-far-trees-1.png",
        (107.0, 322.0, 1237.0, 608.0)
    ),
    piece!(
        2,
        "masters/backdrop/bt-ink-far-trees-2.png",
        (32.0, 237.0, 1311.0, 563.0)
    ),
];
/// The trunks, each a different tree.
const TREES: [Piece; 9] = [
    piece!(
        3,
        "masters/backdrop/bt-ink-trunk-1.png",
        (18.0, 83.0, 737.0, 976.0)
    ),
    piece!(
        4,
        "masters/backdrop/bt-ink-trunk-2.png",
        (30.0, 24.0, 723.0, 996.0)
    ),
    piece!(
        5,
        "masters/backdrop/bt-ink-trunk-3.png",
        (24.0, 49.0, 754.0, 987.0)
    ),
    piece!(
        6,
        "masters/backdrop/bt-ink-trunk-4.png",
        (27.0, 32.0, 754.0, 1004.0)
    ),
    piece!(
        7,
        "masters/backdrop/bt-ink-trunk-5.png",
        (26.0, 57.0, 741.0, 974.0)
    ),
    piece!(
        8,
        "masters/backdrop/bt-ink-trunk-6.png",
        (22.0, 84.0, 733.0, 946.0)
    ),
    piece!(
        9,
        "masters/backdrop/bt-ink-trunk-7.png",
        (9.0, 45.0, 756.0, 985.0)
    ),
    piece!(
        10,
        "masters/backdrop/bt-ink-trunk-8.png",
        (0.0, 68.0, 768.0, 982.0)
    ),
    piece!(
        11,
        "masters/backdrop/bt-ink-trunk-9.png",
        (39.0, 28.0, 723.0, 998.0)
    ),
];
/// The near card's clumps, each a different bush.
const BUSHES: [Piece; 7] = [
    piece!(
        12,
        "masters/backdrop/bt-ink-bush-1.png",
        (164.0, 119.0, 844.0, 618.0)
    ),
    piece!(
        13,
        "masters/backdrop/bt-ink-bush-2.png",
        (79.0, 105.0, 955.0, 645.0)
    ),
    piece!(
        14,
        "masters/backdrop/bt-ink-bush-3.png",
        (128.0, 108.0, 873.0, 626.0)
    ),
    piece!(
        15,
        "masters/backdrop/bt-ink-bush-4.png",
        (128.0, 90.0, 910.0, 690.0)
    ),
    piece!(
        16,
        "masters/backdrop/bt-ink-bush-5.png",
        (118.0, 206.0, 883.0, 636.0)
    ),
    piece!(
        17,
        "masters/backdrop/bt-ink-bush-6.png",
        (177.0, 69.0, 849.0, 633.0)
    ),
    piece!(
        18,
        "masters/backdrop/bt-ink-bush-7.png",
        (93.0, 165.0, 912.0, 667.0)
    ),
];
/// The floor's strips, and where each one's solid sod starts (row): its grass tufts stand above.
const STRIPS: [(Piece, f64); 3] = [
    (
        piece!(
            19,
            "masters/backdrop/bt-ink-ground-1.png",
            (27.0, 321.0, 1303.0, 551.0)
        ),
        386.0,
    ),
    (
        piece!(
            20,
            "masters/backdrop/bt-ink-ground-2.png",
            (10.0, 270.0, 1334.0, 524.0)
        ),
        344.0,
    ),
    (
        piece!(
            21,
            "masters/backdrop/bt-ink-ground-3.png",
            (68.0, 313.0, 1280.0, 558.0)
        ),
        344.0,
    ),
];
/// The mound's picture, and its size.
const MOUND_PATH: &str = "masters/backdrop/bt-ink-mound-1.png";
const MOUND_PNG: &[u8] = art!("masters/backdrop/bt-ink-mound-1.png");

/// The mound's texture.
fn mound() -> TextureId {
    tex(&piece_name(MOUND_PATH))
}

/// A piece's texture name, from its art's path: `masters/backdrop/bt-ink-sky-1.png` is
/// `backdrop/bt-ink-sky-1`.
fn piece_name(path: &str) -> String {
    let path = path.strip_prefix("masters/").unwrap_or(path);
    path.strip_suffix(".png").unwrap_or(path).to_string()
}

impl Piece {
    fn texture(&self) -> TextureId {
        tex(&piece_name(self.path))
    }
}
const MOUND_SIZE: (f64, f64) = (1536.0, 640.0);
/// How far the far bands overlap at their ragged ends.
const OVERLAP: f64 = 70.0;
/// How far the floor's strips overlap: wide, so one meadow blends into the next (its grass, its
/// flowers, the depth of its soil) rather than meeting it at a line.
const STRIP_OVERLAP: f64 = 240.0;
/// The earth under the floor: its colour, from the strips' dark earth.
fn earth() -> Color {
    Color::srgb8(26, 34, 44, 255)
}

/// The pictures cut as paper (`DECISIONS.md`, 2026-11-15, "a pop-up book look"), each with its
/// shadow named `<piece>-shadow`: all but the sky and the far bands, whose soft tops would
/// take a hard rim.
fn papered(id: TextureId) -> bool {
    id == mound()
        || TREES.iter().chain(&BUSHES).any(|p| p.texture() == id)
        || STRIPS.iter().any(|(p, _)| p.texture() == id)
}

/// Every piece's texture and picture.
/// The vignette's own textures' names, for `crate::textures` (AgenticEngine track P step 4): each
/// piece (with its shadow where papered), the book's, the flare's ring and the try-out's cards.
pub(crate) fn texture_names() -> Vec<String> {
    let papered_piece = |p: &Piece| {
        TREES.iter().chain(&BUSHES).any(|q| q.path == p.path)
            || STRIPS.iter().any(|(q, _)| q.path == p.path)
    };
    let mut out = Vec::new();
    let all = std::iter::once(&SKY_PIECE)
        .chain(&FARS)
        .chain(&TREES)
        .chain(&BUSHES)
        .chain(STRIPS.iter().map(|(p, _)| p));
    for p in all {
        let name = piece_name(p.path);
        if papered_piece(p) {
            out.push(format!("{name}-shadow"));
        }
        out.push(name);
    }
    let mound = piece_name(MOUND_PATH);
    out.push(format!("{mound}-shadow"));
    out.push(mound);
    out.extend([WHITE, GRAIN, PAGES, GUTTER, FACING, RING].map(String::from));
    let (folds, doors) = paper::tryout(FLOOR, CEILING);
    out.extend((0..folds.len()).map(|i| format!("card/fold-{i}")));
    out.extend((0..doors.len()).map(|i| format!("card/door-{i}")));
    out
}

fn pieces() -> Vec<(TextureId, &'static [u8])> {
    std::iter::once(&SKY_PIECE)
        .chain(&FARS)
        .chain(&TREES)
        .chain(&BUSHES)
        .chain(STRIPS.iter().map(|(p, _)| p))
        .map(|p| (p.texture(), p.png))
        .chain([(mound(), MOUND_PNG)])
        .collect()
}

/// The camera's distance in front of the playfield plane: the cards behind and in front draw at
/// `DISTANCE / (DISTANCE + depth)` about the view's center and scroll by that.
pub const DISTANCE: f64 = 1500.0;
/// The cards' depths behind the playfield (the ferns' in front of it).
const FAR_DEPTH: f64 = 2500.0;
const DISTANT_DEPTH: f64 = 1500.0;
const MID_DEPTH: f64 = 800.0;
const NEAR_DEPTH: f64 = -350.0;

/// The scale a card at `depth` draws at.
fn card_scale(depth: f64) -> f64 {
    DISTANCE / (DISTANCE + depth)
}

/// The y in a card at scale `s` that shows at `screen_y` (the camera's y never moves).
fn card_y(screen_y: f64, s: f64) -> f64 {
    VIEW.1 * 0.5 + (screen_y - VIEW.1 * 0.5) / s
}

/// The x range a card at scale `s` shows as the camera crosses the level, with `margin` either
/// side (in card units).
fn card_span(s: f64, margin: f64) -> (f64, f64) {
    let half = VIEW.0 * 0.5;
    (half - half / s - margin, WIDTH - half + half / s + margin)
}

/// How far left of the level the camera may see: the book's edge, past the page.
const MARGIN: f64 = 260.0;
/// Where the book folds: the right edge the view reaches with the wanderer at the end wall (the
/// gutter's shadow at the right).
const FOLD_X: f64 = 5575.0;
/// The page edge's width (its stack of pages), and the gutter's.
const PAGE_EDGE: f64 = 28.0;
const GUTTER_WIDTH: f64 = 360.0;
/// Over the cards and the playfield, under the ferns: the book's edge and its gutter.
const BOOK_LAYER: i32 = 95;
/// The grain's layer on the screen: over the HUD, under the fade.
const GRAIN_LAYER: i32 = 90;
/// The grain's picture's size (stretched over the view), and how strong it lies.
const GRAIN_SIZE: (u32, u32) = (1024, 576);
const GRAIN_ALPHA: f32 = 0.05;

/// A hash of `(x, y, seed)` to 0..1, for the paper's procedural pictures.
fn noise(x: u32, y: u32, seed: u32) -> f64 {
    let mut h = x
        .wrapping_mul(0x8da6_b343)
        .wrapping_add(y.wrapping_mul(0xd816_3841))
        .wrapping_add(seed.wrapping_mul(0xcb1a_b31f));
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    f64::from(h & 0xffff) / 65535.0
}

/// Smooth noise: `noise` at the corners of `cell`-pixel cells, eased between them.
fn smooth(x: u32, y: u32, cell: u32, seed: u32) -> f64 {
    let (cx, cy) = (x / cell, y / cell);
    let (fx, fy) = (
        ramp(f64::from(x % cell) / f64::from(cell)),
        ramp(f64::from(y % cell) / f64::from(cell)),
    );
    let at = |i: u32, j: u32| noise(cx + i, cy + j, seed);
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    top + (bottom - top) * fy
}

/// The paper's grain: a fine tooth over a broad mottling, light and dark, mostly clear.
fn grain() -> Result<Image, String> {
    let (w, h) = GRAIN_SIZE;
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let tooth = smooth(x, y, 2, 1) - 0.5;
            let mottle = smooth(x, y, 24, 5) - 0.5;
            let v = tooth * 0.9 + mottle * 0.25;
            let (shade, a) = if v >= 0.0 {
                (250u8, (v * 255.0).min(255.0) as u8)
            } else {
                (60u8, (-v * 255.0).min(255.0) as u8)
            };
            rgba.extend([shade, shade.saturating_sub(12), shade.saturating_sub(30), a]);
        }
    }
    Image::new((w, h), rgba)
}

/// The stack of pages at the book's edge: cream, ruled with fine darker page lines, 8 wide.
fn pages() -> Result<Image, String> {
    let (w, h) = (PAGE_EDGE as u32, 8u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..h {
        for x in 0..w {
            let line = x % 4 == 3 || noise(x, 0, 11) > 0.85;
            let (r, g, b) = if line {
                (170, 155, 128)
            } else {
                (236, 226, 200)
            };
            rgba.extend([r, g, b, 255]);
        }
    }
    Image::new((w, h), rgba)
}

/// The gutter's shadow over the page as it curves down into the fold: clear, then deepening
/// slowly and more steeply toward the crease, eased at both ends as a curve's falling light is.
fn gutter() -> Result<Image, String> {
    let w = 128u32;
    let mut rgba = Vec::with_capacity((w * 4 * 4) as usize);
    for _ in 0..4 {
        for x in 0..w {
            let t = f64::from(x) / f64::from(w - 1);
            let shade = 0.96 * engine_core::math::pow(ramp(t), 1.4);
            rgba.extend([10, 12, 22, (shade * 255.0).round() as u8]);
        }
    }
    Image::new((w, 4), rgba)
}

/// How wide the facing page shows past the fold, and its paper's colour in the dusk (dimmer than
/// the painted page's cream, unpainted).
const FACING_WIDTH: f64 = 900.0;
fn facing_paper() -> [f64; 3] {
    [118.0, 110.0, 92.0]
}

/// The facing page past the fold: rising out of the crease's dark, its paper catching the light as
/// it curves up, then lying flat and plain (the next spread, unpainted).
fn facing() -> Result<Image, String> {
    let w = 128u32;
    let dark = [10.0, 12.0, 22.0];
    let paper = facing_paper();
    let mut rgba = Vec::with_capacity((w * 4 * 4) as usize);
    for _ in 0..4 {
        for x in 0..w {
            let t = f64::from(x) / f64::from(w - 1);
            // Out of the crease over the first eighth, a soft highlight where it turns, then flat.
            let rise = ramp(t / 0.12);
            let turn = 0.12 * (1.0 - ((t - 0.16) / 0.1).abs()).max(0.0);
            for c in 0..3 {
                let v = dark[c] + (paper[c] - dark[c]) * rise + 255.0 * turn * rise;
                rgba.push(v.round().clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    Image::new((w, 4), rgba)
}

/// The book's edge at the level's start: past the page, the dark of the table; at the page's
/// edge, its stack of pages. Its gutter at the level's end. And the paper's grain over the view.
fn book(scene: &mut Scene) {
    let tall = VIEW.1 + 200.0;
    let table = Visual::Sprite(Sprite {
        texture: tex(WHITE),
        source: Rect {
            x: 1.0,
            y: 1.0,
            width: 2.0,
            height: 2.0,
        },
        size: (MARGIN + 400.0, tall),
        anchor: (1.0, 0.0),
        tint: Color::srgb8(8, 10, 18, 255),
    });
    let edge = scene.add(
        Pass::World,
        None,
        BOOK_LAYER,
        table,
        Transform::at(-PAGE_EDGE, -100.0),
    );
    scene.set_lit(edge, 0.0);
    let pages = scene.add(
        Pass::World,
        None,
        BOOK_LAYER,
        Visual::Sprite(Sprite {
            texture: tex(PAGES),
            source: Rect {
                x: 0.0,
                y: 0.0,
                width: PAGE_EDGE,
                height: 8.0,
            },
            size: (PAGE_EDGE, tall),
            anchor: (1.0, 0.0),
            tint: Color::WHITE,
        }),
        Transform::at(0.0, -100.0),
    );
    scene.set_lit(pages, 0.0);
    let fold = scene.add(
        Pass::World,
        None,
        BOOK_LAYER,
        Visual::Sprite(Sprite {
            texture: tex(GUTTER),
            source: Rect {
                x: 0.0,
                y: 1.0,
                width: 64.0,
                height: 2.0,
            },
            size: (GUTTER_WIDTH, tall),
            anchor: (1.0, 0.0),
            tint: Color::WHITE,
        }),
        Transform::at(FOLD_X, -100.0),
    );
    scene.set_lit(fold, 0.0);
    // Past the fold, the facing page rising out of the crease: plain paper, nothing painted on it.
    let spine = scene.add(
        Pass::World,
        None,
        BOOK_LAYER,
        Visual::Sprite(Sprite {
            texture: tex(FACING),
            source: Rect {
                x: 0.0,
                y: 1.0,
                width: 128.0,
                height: 2.0,
            },
            size: (FACING_WIDTH, tall),
            anchor: (0.0, 0.0),
            tint: Color::WHITE,
        }),
        Transform::at(FOLD_X, -100.0),
    );
    scene.set_lit(spine, 0.0);
    scene.add(
        Pass::Screen,
        None,
        GRAIN_LAYER,
        Visual::Sprite(Sprite {
            texture: tex(GRAIN),
            source: Rect {
                x: 0.0,
                y: 0.0,
                width: f64::from(GRAIN_SIZE.0),
                height: f64::from(GRAIN_SIZE.1),
            },
            size: VIEW,
            anchor: (0.0, 0.0),
            tint: Color::linear(1.0, 1.0, 1.0, GRAIN_ALPHA),
        }),
        Transform::IDENTITY,
    );
}

/// Where on the ferns' card the first clump may stand (its hinge): its left edge then meets the
/// book's edge as the camera starts.
const FERN_START: f64 = 700.0;

/// How far up (0 flat, 1 standing) a piece hinged at screen x `x`, `half` screen pixels wide each
/// way, stands: up as it comes `FOLD_BAND` in from either side of the screen (its own half width
/// counted), down again as it leaves.
fn standing_at(x: f64, half: f64) -> f64 {
    let shown = ((x + half) / (half + FOLD_BAND)).min((VIEW.0 + half - x) / (half + FOLD_BAND));
    ramp(shown).max(FOLD_FLAT)
}

/// [`standing_at`] for something on the playfield at world x `x` with the view centred on `cx`.
fn standing(x: f64, half: f64, cx: f64) -> f64 {
    standing_at(VIEW.0 * 0.5 + (x - cx), half)
}

/// The beetle's half width on screen, for its folding.
const BEETLE_HALF: f64 = 80.0;

/// How far in from a screen edge a piece of scenery takes to fold up (screen pixels), and how
/// flat it lies before (a sliver, so it never vanishes outright).
const FOLD_BAND: f64 = 300.0;
const FOLD_FLAT: f64 = 0.02;

/// The trunks' size on screen against their pictures': the mid card's, and the distant card's.
const TREE_SIZE: f64 = 0.62;
const DISTANT_TREE_SIZE: f64 = 0.4;
/// Where the distant trunks' feet show on screen: behind the floor, so they rise out of the
/// mist beyond it.
const DISTANT_FEET: f64 = 960.0;

/// Where the trunks' feet show on screen: below the floor's grass line (900) by their root flares'
/// height, so the floor covers their roots and mushrooms and the trunks rise out of the ground.
const TRUNK_FEET: f64 = 1040.0;

/// A piece of scenery standing on a card: its node, its hinge (its base, in its card's units), its
/// sprite's scale, its card's scale, and its half width (card units); whether it folds up into view.
pub struct Card {
    pub node: NodeId,
    pub shadow: Option<NodeId>,
    pub hinge: (f64, f64),
    pub scale: f64,
    pub card: f64,
    pub half: f64,
    pub mirror: bool,
    pub folds: bool,
}

/// The layer groups, back to front: the sky flat and still; then the cards (`DECISIONS.md`,
/// 2026-11-15, "a pop-up book look"): the far trees 2500 behind the playfield and the mid trunks
/// 800, the playfield, the ferns 350 in front. Depth blur and fog fall on them by their depth.
pub fn groups() -> Vec<LayerGroup> {
    let card = |layers: std::ops::RangeInclusive<i32>, depth: f64| LayerGroup {
        depth: Some(depth),
        ..LayerGroup::new(layers)
    };
    let mut sky = LayerGroup::new(SKY_LAYER - 50..=SKY_LAYER + 50);
    sky.parallax = (0.0, 1.0);
    vec![
        sky,
        card(FAR_LAYER - 30..=FAR_LAYER + 30, FAR_DEPTH),
        // Distant and soft, so drawn at half resolution.
        LayerGroup {
            scale: 0.5,
            ..card(DISTANT_LAYER - 15..=DISTANT_LAYER + 15, DISTANT_DEPTH)
        },
        card(MID_LAYER - 30..=MID_LAYER + 30, MID_DEPTH),
        card(-50..=99, 0.0),
        card(NEAR_LAYER - 30..=NEAR_LAYER + 30, NEAR_DEPTH),
    ]
}

/// A sprite of `source` (x, y, width, height) in `texture`, drawn at its own size from `anchor`,
/// tinted by `tint`.
fn sprite_tinted(
    texture: TextureId,
    source: (f64, f64, f64, f64),
    anchor: (f64, f64),
    tint: Color,
) -> Visual {
    Visual::Sprite(Sprite {
        texture,
        source: Rect {
            x: source.0,
            y: source.1,
            width: source.2,
            height: source.3,
        },
        size: (source.2, source.3),
        anchor,
        tint,
    })
}

/// A sprite of `source` in `texture`, untinted.
fn sprite(texture: TextureId, source: (f64, f64, f64, f64), anchor: (f64, f64)) -> Visual {
    sprite_tinted(texture, source, anchor, Color::WHITE)
}

/// A transform at `at`, scaled by `scale` and mirrored in x when `mirror`.
fn placed(at: (f64, f64), scale: f64, mirror: bool) -> Transform {
    let mut t = Transform::at(at.0, at.1);
    t.scale = (if mirror { -scale } else { scale }, scale);
    t
}

/// The backdrop's paper rim, in its pictures' pixels (they show at about their own size).
const BACKDROP_RIM: u32 = 3;
/// Each rig's paper rim, in its master's pixels: about 2 on screen at its scale.
const RIMS: [u32; 2] = [14, 12];
/// A shadow's tint, and how far down and right it falls on screen: the scenery's and the
/// characters'.
const SHADOW: (f32, f32) = (0.02, 0.65);
const CARD_SHADOW: (f64, f64) = (26.0, 18.0);
const FIGURE_SHADOW: (f64, f64) = (12.0, 8.0);

/// The characters' rims: a muted cream, unlit, that sits in the dusk.
fn rim_tint() -> Color {
    Color::linear(0.5, 0.46, 0.38, 1.0)
}

fn shadow_tint() -> Color {
    Color::linear(0.0, 0.0, SHADOW.0, SHADOW.1)
}

/// The scale of the card `layer` is on.
fn scale_of(layer: i32) -> f64 {
    if (FAR_LAYER - 30..=FAR_LAYER + 30).contains(&layer) {
        card_scale(FAR_DEPTH)
    } else if (DISTANT_LAYER - 15..=DISTANT_LAYER + 15).contains(&layer) {
        card_scale(DISTANT_DEPTH)
    } else if (MID_LAYER - 30..=MID_LAYER + 30).contains(&layer) {
        card_scale(MID_DEPTH)
    } else if (NEAR_LAYER - 30..=NEAR_LAYER + 30).contains(&layer) {
        card_scale(NEAR_DEPTH)
    } else {
        1.0
    }
}

/// Adds `visual` at `at` on `layer`; a paper picture's shadow goes first, a layer behind it,
/// fallen `CARD_SHADOW` down and right on screen.
fn add_card(
    scene: &mut Scene,
    layer: i32,
    visual: Visual,
    at: Transform,
) -> (NodeId, Option<NodeId>) {
    let shadow = match &visual {
        Visual::Sprite(sprite) if papered(sprite.texture) => {
            let s = scale_of(layer);
            let mut shade = *sprite;
            shade.texture = crate::textures::derived(sprite.texture, "-shadow");
            shade.source = Rect {
                x: sprite.source.x * 0.5,
                y: sprite.source.y * 0.5,
                width: sprite.source.width * 0.5,
                height: sprite.source.height * 0.5,
            };
            shade.tint = shadow_tint();
            let mut fallen = at;
            fallen.translation.0 += CARD_SHADOW.0 / s;
            fallen.translation.1 += CARD_SHADOW.1 / s;
            Some(scene.add(Pass::World, None, layer - 1, Visual::Sprite(shade), fallen))
        }
        _ => None,
    };
    (scene.add(Pass::World, None, layer, visual, at), shadow)
}
/// One backdrop picture as room 1 places it (AgenticEngine track E step 5): its picture by name,
/// the part of it shown, its anchor and tint, its scene layer, where its node stands, its scale
/// and mirror, a size when it stretches, and, for a pop-up card, its depth (0 for none) and
/// whether it folds up into view.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub picture: String,
    pub source: (f64, f64, f64, f64),
    pub anchor: (f64, f64),
    pub tint: Color,
    pub layer: i32,
    pub at: (f64, f64),
    pub scale: f64,
    pub mirror: bool,
    pub size: Option<(f64, f64)>,
    pub depth: f64,
    pub folds: bool,
}

/// A piece's placement.
#[allow(clippy::too_many_arguments)]
fn piece_card(
    p: &Piece,
    source: (f64, f64, f64, f64),
    anchor: (f64, f64),
    layer: i32,
    at: (f64, f64),
    scale: f64,
    mirror: bool,
    depth: f64,
    folds: bool,
) -> Placement {
    Placement {
        picture: piece_name(p.path),
        source,
        anchor,
        tint: Color::WHITE,
        layer,
        at,
        scale,
        mirror,
        size: None,
        depth,
        folds,
    }
}

/// Room 1's backdrop, back to front, as placed by code.
pub fn placements() -> Vec<Placement> {
    let mut out = Vec::new();
    let source = |p: &Piece| (p.bbox.0, p.bbox.1, p.bbox.2 - p.bbox.0, p.bbox.3 - p.bbox.1);
    // The sky's painted middle, scaled to cover the view, still; its amber low, behind the far
    // bands' feet.
    let (sx, sy, sw, sh) = source(&SKY_PIECE);
    let cover = (VIEW.0 / sw).max(VIEW.1 / sh) * 1.05;
    out.push(piece_card(
        &SKY_PIECE,
        (sx, sy, sw, sh),
        (0.5, 0.5),
        SKY_LAYER,
        (0.0, VIEW.1 * 0.5),
        cover,
        false,
        0.0,
        false,
    ));

    // The far card: the two bands in turn, overlapping, their feet at y 905. A continuous band:
    // folding one would open a gap at its neighbour.
    let s = card_scale(FAR_DEPTH);
    let scale = 1.0 / s;
    let widest = FARS.iter().map(|p| source(p).2).fold(0.0, f64::max);
    let (from, to) = card_span(s, widest * scale);
    let mut x = from;
    let mut i = 0;
    while x < to {
        let p = &FARS[i % FARS.len()];
        let (_, _, w, _) = source(p);
        let hinge = (x + w * scale * 0.5, card_y(905.0, s));
        out.push(piece_card(
            p,
            source(p),
            (0.5, 1.0),
            FAR_LAYER,
            hinge,
            scale,
            i % 3 == 2,
            FAR_DEPTH,
            false,
        ));
        x += (w - OVERLAP) * scale;
        i += 1;
    }

    // The distant card: the trunks again, smaller and the other way round, a row of forest half
    // lost in the mist between the far bands and the mid card.
    let s = card_scale(DISTANT_DEPTH);
    let scale = DISTANT_TREE_SIZE / s;
    let (from, to) = card_span(s, 0.0);
    let count = TREES.len();
    for (k, p) in TREES.iter().rev().enumerate() {
        let hinge = (
            from + (to - from) * (k as f64 + 0.15) / count as f64,
            card_y(DISTANT_FEET, s),
        );
        out.push(piece_card(
            p,
            source(p),
            (0.5, 1.0),
            DISTANT_LAYER,
            hinge,
            scale,
            k % 2 == 0,
            DISTANT_DEPTH,
            true,
        ));
    }

    // The mid card: every trunk once, rising from behind the floor, at `TREE_SIZE` of its picture
    // so the crowns leave the sky open.
    let s = card_scale(MID_DEPTH);
    let scale = TREE_SIZE / s;
    let (from, to) = card_span(s, 0.0);
    let count = TREES.len();
    for (k, p) in TREES.iter().enumerate() {
        let hinge = (
            from + (to - from) * (k as f64 + 0.5) / count as f64,
            card_y(TRUNK_FEET, s),
        );
        out.push(piece_card(
            p,
            source(p),
            (0.5, 1.0),
            MID_LAYER,
            hinge,
            scale,
            k % 2 == 1,
            MID_DEPTH,
            true,
        ));
    }

    // The playfield: dark earth under the floor, then the strips in turn, overlapping, each grass
    // line at the floor.
    out.push(Placement {
        picture: WHITE.to_string(),
        source: (1.0, 1.0, 2.0, 2.0),
        anchor: (0.0, 0.0),
        tint: earth(),
        layer: GROUND_LAYER - 1,
        at: (-MARGIN, FLOOR + 40.0),
        scale: 1.0,
        mirror: false,
        size: Some((WIDTH + 2.0 * MARGIN, 400.0)),
        depth: 0.0,
        folds: false,
    });
    let mut x = -STRIP_OVERLAP;
    let mut i = 0;
    while x < WIDTH + STRIP_OVERLAP {
        let (p, grass) = &STRIPS[i % STRIPS.len()];
        let (sx, sy, w, h) = source(p);
        out.push(piece_card(
            p,
            (sx, sy, w, h),
            (0.0, (grass - sy) / h),
            GROUND_LAYER,
            (x, FLOOR),
            1.0,
            false,
            0.0,
            false,
        ));
        x += w - STRIP_OVERLAP;
        i += 1;
    }
    // The mound, just behind the floor, its base below the floor's grass line.
    let (mw, mh) = MOUND_SIZE;
    out.push(Placement {
        picture: piece_name(MOUND_PATH),
        source: (0.0, 0.0, mw, mh),
        anchor: (0.0, 0.0),
        tint: Color::WHITE,
        layer: MOUND_LAYER,
        at: (MOUND_X, FLOOR + MOUND_SINK - MOUND_BASE),
        scale: 1.0,
        mirror: false,
        size: None,
        depth: 0.0,
        folds: false,
    });

    // The near card: every clump once, rising from below the frame, its top just over the floor.
    // Kept inside the page: a clump left of `FERN_START` would hang past the book's edge when the
    // camera is at the start.
    let s = card_scale(NEAR_DEPTH);
    let scale = 1.0 / s;
    let (from, to) = card_span(s, 0.0);
    let from = from.max(FERN_START);
    let clumps = BUSHES.len();
    for (k, p) in BUSHES.iter().enumerate() {
        let (_, _, _, h) = source(p);
        // Its top shows a little above the floor, at y 860 to 900 in turn.
        let top = 860.0 + 20.0 * (k % 3) as f64;
        let hinge = (
            from + (to - from) * (k as f64 + 0.3) / clumps as f64,
            card_y(top + h, s),
        );
        out.push(piece_card(
            p,
            source(p),
            (0.5, 1.0),
            NEAR_LAYER,
            hinge,
            scale,
            k % 3 == 1,
            NEAR_DEPTH,
            true,
        ));
    }
    out
}

/// The scene's cards from `placements`, back to front (`DECISIONS.md`, 2026-11-15: the builder's
/// picks of the owner's kept takes, and "a pop-up book look"). Each with a depth is a pop-up card,
/// returned to fold up into view (when it folds) and to scroll by its depth.
fn build_backdrop(scene: &mut Scene, placements: &[Placement]) -> Vec<Card> {
    let mut cards = Vec::new();
    for p in placements {
        let mut visual = sprite_tinted(tex(&p.picture), p.source, p.anchor, p.tint);
        if let (Some(size), Visual::Sprite(s)) = (p.size, &mut visual) {
            s.size = size;
        }
        let at = if p.scale == 1.0 && !p.mirror {
            Transform::at(p.at.0, p.at.1)
        } else {
            placed(p.at, p.scale, p.mirror)
        };
        let (node, shadow) = add_card(scene, p.layer, visual, at);
        if p.depth != 0.0 {
            cards.push(Card {
                node,
                shadow,
                hinge: p.at,
                scale: p.scale,
                card: card_scale(p.depth),
                half: p.source.2 * p.scale * 0.5,
                mirror: p.mirror,
                folds: p.folds,
            });
        }
    }
    cards
}

/// The scene's cards, as room 1 places them.
fn backdrop(scene: &mut Scene) -> Vec<Card> {
    build_backdrop(scene, &placements())
}

/// Loads every picture the vignette draws, and its layer groups: the wanderer's parts and the
/// backdrop.
pub fn load(gpu: &Gpu, renderer: &mut Renderer) -> Result<(), String> {
    // Every picture by name (AgenticEngine track P step 4), numbered as `crate::textures` numbers
    // them; the atlas's names are checked against its list at the end.
    let rigs: [&Rig; 2] = [&figure::RIG, &thorn_beetle::RIG];
    let mut named = NamedAtlas::new(crate::textures::BASE);
    let named_add = |named: &mut NamedAtlas, name: &str, image: Image| {
        named
            .add(name, "the vignette", image)
            .map_err(|e| e.to_string())
    };
    for (rig, rim) in rigs.into_iter().zip(RIMS) {
        rig.add_paper_to(&mut named, rim)?;
    }
    for (id, png) in pieces() {
        let image = Image::decode_png(png)?;
        let image = if papered(id) {
            cutout::paper(&image, BACKDROP_RIM)?
        } else {
            image
        };
        // The far bands and the floor's strips run into their neighbours: their ends fade over
        // the overlap, after the paper is cut, so neighbours cross-fade (paper and all) and no
        // straight cut shows.
        let ends = FARS
            .iter()
            .map(|p| (p, OVERLAP))
            .chain(STRIPS.iter().map(|(p, _)| (p, STRIP_OVERLAP)))
            .find(|(p, _)| p.texture() == id)
            .map(|(p, overlap)| (p.bbox, overlap));
        let image = match ends {
            Some(((x0, _, x1, _), overlap)) => fade(&image, |x, _| {
                ramp((x - x0) / overlap) * ramp((x1 - x) / overlap)
            })?,
            None => image,
        };
        if papered(id) {
            named_add(
                &mut named,
                &format!("{}-shadow", crate::textures::name_of(id)),
                cutout::shadow(&image)?,
            )?;
        }
        named_add(&mut named, crate::textures::name_of(id), image)?;
    }
    named_add(&mut named, WHITE, Image::new((4, 4), vec![255; 64])?)?;
    named_add(&mut named, GRAIN, grain()?)?;
    named_add(&mut named, PAGES, pages()?)?;
    named_add(&mut named, GUTTER, gutter()?)?;
    named_add(&mut named, FACING, facing()?)?;
    named_add(&mut named, RING, paper::ring()?)?;
    let (folds, doors) = paper::tryout(FLOOR, CEILING);
    for (i, f) in folds.iter().enumerate() {
        let card = paper::card(
            f.rect.w.round() as u32,
            f.rect.h.round() as u32,
            f.kind.into(),
            (0.0, 0.0),
            0x9a9e_0000 + i as u32,
        )?;
        named_add(&mut named, &format!("card/fold-{i}"), card)?;
    }
    for (i, d) in doors.iter().enumerate() {
        let card = paper::card(
            d.rect.w.round() as u32,
            d.rect.h.round() as u32,
            paper::Card::Door,
            (d.seal.0 - d.rect.x, d.seal.1 - d.rect.y),
            0xd002_0000 + i as u32,
        )?;
        named_add(&mut named, &format!("card/door-{i}"), card)?;
    }
    let mut atlas = AtlasBuilder::default();
    let registry = named.finish(&mut atlas)?;
    let (got, want): (Vec<_>, Vec<_>) = (
        registry.iter().map(|(h, n)| (h.id(), n.clone())).collect(),
        crate::textures::REGISTRY
            .iter()
            .map(|(h, n)| (h.id(), n.clone()))
            .collect(),
    );
    if got != want {
        return Err("the atlas's textures differ from crate::textures' names".into());
    }
    renderer.load_atlas(gpu, &atlas)?;
    renderer.set_groups(groups())?;
    Ok(())
}

/// `image` with each pixel's alpha times `by(x, y)` (pixel centres).
fn fade(image: &Image, by: impl Fn(f64, f64) -> f64) -> Result<Image, String> {
    let (w, h) = image.size();
    let mut rgba = image.rgba().to_vec();
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4 + 3) as usize;
            let k = by(f64::from(x) + 0.5, f64::from(y) + 0.5);
            rgba[i] = (f64::from(rgba[i]) * k).round() as u8;
        }
    }
    Image::new((w, h), rgba)
}

/// 0 below 0, 1 above 1, eased between.
fn ramp(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The night sky's colour, #040b17, behind everything.
pub fn sky() -> Color {
    Color::srgb8(4, 11, 23, 255)
}

/// The frame's GPU budget for dynamic resolution, in milliseconds (a 60 Hz frame with room).
const FRAME_BUDGET_MS: f64 = 15.0;

/// The vignette run by the engine's host.
#[derive(Default)]
pub struct VignetteGame {
    pub play: crate::world::Play,
    /// The sound, once the mixer is running (`crate::sound`).
    audio: Option<Audio>,
    /// Steps run, the seed of each step's sounds.
    steps: u64,
    /// With `LANTERNFOLD_FPS` set, frames drawn since the last report and when it was.
    fps: Option<(u32, std::time::Instant)>,
    /// With `LANTERNFOLD_FPS` set, the GPU's timings since the last report.
    gpu_times: Vec<engine_render::renderer::GpuTimings>,
    /// With `dev-reload`, `data/movement.toml` watched while playing (AgenticEngine track C step 4),
    /// opened on the first step; and whether that was tried.
    #[cfg(all(feature = "dev-reload", not(target_arch = "wasm32")))]
    tuning_file: Option<engine_platformer::TuningFile>,
    #[cfg(all(feature = "dev-reload", not(target_arch = "wasm32")))]
    tuning_tried: bool,
}

impl Game for VignetteGame {
    type Action = Action;

    fn config(&self) -> Config {
        Config {
            title: "lanternfold".into(),
            rate_hz: 60,
            max_frame_ns: 250_000_000,
            max_steps: 8,
            fit: Fit::Fixed {
                width: VIEW.0,
                height: VIEW.1,
                max_scale: 4.0,
            },
            wheel_line_px: 40.0,
            // For the frame rate (the owner's ask, 2026-11-16: at least 30 frames a second; it
            // ran 7 to 8 maximized on a 4K screen): no MSAA, which the cut-out art doesn't need
            // (its edges are its pictures' alpha, not geometry; a frame looks the same without)
            // and which at 4K filled five layer groups' targets of about 265 MB each; and dynamic
            // resolution aiming at 60 frames a second, for when the GPU is shared.
            graphics: GraphicsConfig {
                samples: Some(1),
                dynamic_budget_ms: Some(FRAME_BUDGET_MS),
                ..GraphicsConfig::default()
            },
        }
    }

    fn bind(&self, map: &mut ActionMap<Action>) {
        bind(map);
    }

    fn step(&mut self, input: &InputFrame<Action>) {
        #[cfg(all(feature = "dev-reload", not(target_arch = "wasm32")))]
        self.reload_tuning();
        self.play.step(input);
        self.steps += 1;
        if let Some(audio) = &mut self.audio {
            let play = &self.play;
            audio.step(
                play.heard(),
                self.steps,
                play.camera().position().0,
                play.danger(),
            );
        }
    }

    fn audio(&self) -> Option<AudioSetup> {
        Some(AudioSetup::new(sound::config()))
    }

    /// The score and the bed are cut at the device's rate (48 kHz if the host didn't say).
    fn audio_started(&mut self, sender: Sender, info: AudioInfo) {
        match Audio::new(sender, info.sample_rate.unwrap_or(48_000)) {
            Ok(audio) => self.audio = Some(audio),
            Err(e) => eprintln!("lanternfold: no sound ({e})"),
        }
    }

    fn audio_report(&mut self, report: &Report) {
        if let Some(audio) = &mut self.audio
            && let Some([a, b]) = audio.players()
        {
            audio.set_clock(Clock {
                now: report.frame,
                taken: [report.taken(a), report.taken(b)],
            });
        }
    }

    /// With `LANTERNFOLD_FPS` set in the environment, prints the frames drawn a second every five
    /// seconds (for measuring the frame rate; the host has no readout without a font).
    fn draw(&mut self, _alpha: f64, _viewport: &Viewport) {
        if self.fps.is_none() && std::env::var_os("LANTERNFOLD_FPS").is_some() {
            self.fps = Some((0, std::time::Instant::now()));
        }
        if let Some((frames, since)) = &mut self.fps {
            *frames += 1;
            let seconds = since.elapsed().as_secs_f64();
            if seconds >= 5.0 {
                eprintln!(
                    "lanternfold: {:.1} frames a second",
                    f64::from(*frames) / seconds
                );
                let times = std::mem::take(&mut self.gpu_times);
                if let Some(first) = times.first() {
                    let n = times.len() as f64;
                    let mean = |f: &dyn Fn(&engine_render::renderer::GpuTimings) -> f64| {
                        times.iter().map(f).sum::<f64>() / n
                    };
                    let mut line = format!("  GPU {:.2} ms:", mean(&|g| g.frame_ms));
                    for (label, _) in &first.passes {
                        let ms = mean(&|g| {
                            g.passes
                                .iter()
                                .filter(|(l, _)| l == label)
                                .map(|(_, v)| v)
                                .sum::<f64>()
                        });
                        line += &format!(" {label} {ms:.2}");
                    }
                    eprintln!("{line}");
                }
                *frames = 0;
                *since = std::time::Instant::now();
            }
        }
    }

    fn scene(&self) -> Option<&Scene> {
        Some(self.play.scene())
    }

    fn clear_color(&self) -> Color {
        sky()
    }

    /// The vignette has no pause yet; losing focus changes nothing.
    fn focus_changed(&mut self, _focused: bool) {}

    /// With `LANTERNFOLD_FPS` set, collects the GPU's timings for [`Game::draw`]'s report; the
    /// host draws the frame.
    fn render(&mut self, graphics: &mut Graphics, _target: &engine_render::gpu::Target) -> bool {
        if self.fps.is_some() {
            self.gpu_times.extend(graphics.renderer.take_gpu_timings());
        }
        false
    }

    fn load(&mut self, graphics: &mut Graphics) {
        if std::env::var_os("LANTERNFOLD_FPS").is_some() {
            graphics.renderer.set_gpu_timing(true);
        }
        if let Err(error) = load(graphics.gpu, graphics.renderer) {
            eprintln!("lanternfold: could not load the vignette's pictures: {error}");
        }
    }
}

#[cfg(all(feature = "dev-reload", not(target_arch = "wasm32")))]
impl VignetteGame {
    /// The dev build's tuning reload (AgenticEngine `DECISIONS.md`, 2026-11-18, "Track C step 4"
    /// and "Track C's demo, and lanternfold's reload"): `data/movement.toml` is opened on the first
    /// step and polled a few times a second; a good save becomes the wanderer's tuning at once, a
    /// bad one is reported and the last good tuning kept.
    fn reload_tuning(&mut self) {
        if !self.tuning_tried {
            self.tuning_tried = true;
            let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/movement.toml");
            match engine_platformer::TuningFile::open(path, std::time::Duration::from_millis(250)) {
                Ok((file, t)) => {
                    self.play.set_tuning(t);
                    self.tuning_file = Some(file);
                }
                Err(e) => eprintln!("lanternfold: the tuning isn't watched: {e}"),
            }
        }
        if let Some(file) = &mut self.tuning_file {
            match file.poll(std::time::Instant::now()) {
                Some(Ok(t)) => {
                    eprintln!("lanternfold: data/movement.toml reloaded");
                    self.play.set_tuning(t);
                }
                Some(Err(e)) => {
                    eprintln!("lanternfold: the tuning kept, the save has an error: {e}")
                }
                None => {}
            }
        }
    }
}
