//! The pictured pages (AgenticEngine track L step 4; its `DECISIONS.md`, 2026-11-19, "Track L step
//! 4, lanternfold's first page"): the double jump's page, an engine-story tutorial page.
//!
//! - **The page:** `data/pages/double-jump.page.toml`.
//! - **The card:** `page/paper`, a cream card with a torn, inked edge painted here in code until
//!   the art session paints the pictured pages.
//! - **The figure:** the wanderer itself, looping a double jump.
//! - **The button:** jump's, as the engine's paper cap. lanternfold's painted blank buttons come
//!   with a later engine change.
//!
//! With every power on (`LANTERNFOLD_MOVES=all`) the page folds up at the start of room 1, and
//! folds away the first time the double jump is used.
//!
//! The wanderer's body has no clips: its pose is worked out each step from how it moves
//! (`crate::figure`). So the page's clip is sampled from that pose through a real double jump: the
//! engine's controller with lanternfold's tuning and every power, filling `figure::Motion` as the
//! vignette does, the clothes swinging, every bone's pose keyed each step. Its rise is shown
//! lowered, so that the top of the second jump stands [`PEAK`] rig units above the feet and the
//! figure stays on the card (mine).

use engine_core::bone_clip::{BoneClip, BoneTrack};
use engine_core::ease::Ease;
use engine_core::skeleton::Pose;
use engine_core::timeline::{Key, Track};
use engine_core::transform::Transform as Affine2;
use engine_core::vec::IVec2;
use engine_cutout::figure::{Figure, View, ViewClip};
use engine_physics::{Aabb, SolidBox, Solids};
use engine_platform::input::{ActionMap, Device, InputFrame};
use engine_render::gpu::Gpu;
use engine_render::image::Image;
use engine_render::renderer::Renderer;
use engine_render::scene::{MeshId, Scene};
use engine_story::glyph::{button_for, fallback};
use engine_story::{Figures, Page, PageDoc};

use crate::figure::{self, Clothes};
use crate::movement::{Body, Controls, Powers};
use crate::vignette::{Action, HERO_SCALE, HERO_SIZE, LANTERN_SIZE, bind};

/// The card's picture's name and size in texels.
pub const CARD: &str = "page/paper";
pub const CARD_TEXELS: (u32, u32) = (240, 180);
/// The page's clip.
pub const CLIP: &str = "double-jump";
/// How high the second jump's top is drawn above the feet, in the rig's units (mine).
pub const PEAK: f64 = 420.0;
/// The meshes the jump's caps are loaded as, keyboard's and pad's.
const KEY_MESH: MeshId = MeshId(7_000);
const PAD_MESH: MeshId = MeshId(7_001);
/// Where the card's bottom middle stands on the screen (1920 by 1080), and its layer (mine).
const AT: (f64, f64) = (960.0, 520.0);
const LAYER: i32 = 900;
const DT: f64 = 1.0 / 60.0;

/// The cap's mesh for `device`.
pub fn mesh_of(device: Device) -> MeshId {
    match device {
        Device::Gamepad => PAD_MESH,
        _ => KEY_MESH,
    }
}

fn hash(x: u32, y: u32) -> f64 {
    let mut h = x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77) ^ 0x5bd1_e995;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    (h % 10_000) as f64 / 10_000.0
}

/// How far in from the card's edge the paper is torn at `t` along it, in texels (2 to 7).
fn tear(side: u32, t: u32) -> f64 {
    let coarse = hash(side, t / 6);
    let next = hash(side, t / 6 + 1);
    let f = (t % 6) as f64 / 6.0;
    2.0 + 5.0 * (coarse + (next - coarse) * f)
}

/// The card: cream paper with a torn edge, inked just inside the tear.
pub fn card() -> Result<Image, String> {
    let (w, h) = CARD_TEXELS;
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let inside = [
                x as f64 - tear(0, y),
                (w - 1 - x) as f64 - tear(1, y),
                y as f64 - tear(2, x),
                (h - 1 - y) as f64 - tear(3, x),
            ]
            .into_iter()
            .fold(f64::MAX, f64::min);
            let grain = (hash(x / 2, y / 2) * 10.0) as u8;
            let px = if inside < 0.0 {
                [0, 0, 0, 0]
            } else if inside < 1.5 {
                [64, 48, 40, 255]
            } else {
                [232 + grain / 2, 222 + grain / 2, 198 + grain, 255]
            };
            rgba.extend(px);
        }
    }
    Image::new((w, h), rgba)
}

/// One step's pose of the wanderer, with the height its feet are off the ground in world units.
struct Sampled {
    pose: Pose,
    height: f64,
}

/// The wanderer through a double jump on a floor, one sample a step: standing, the jump held,
/// the second jump near the top, the landing, standing again.
fn double_jump() -> Vec<Sampled> {
    let tuning = crate::movement::tuning();
    let skeleton = figure::RIG.skeleton();
    let floor = 1000;
    let solids = Solids::new(
        vec![SolidBox {
            aabb: Aabb::new(IVec2::new(-4000, floor), IVec2::new(8000, 400)),
            layer: 1,
            height: None,
        }],
        None,
        64,
    );
    let mut body = Body::new((0.0, floor as f64 - HERO_SIZE.1), HERO_SIZE);
    let mut clothes = Clothes::new(&skeleton, HERO_SCALE);
    let mut out = Vec::new();
    // Twice through: the first settles the clothes, the second is kept.
    for round in 0..2 {
        let (mut airborne, mut landing, mut jumped, mut second, mut landed) = (
            None::<f64>,
            0.0_f64,
            None::<usize>,
            None::<usize>,
            None::<usize>,
        );
        let mut step = 0;
        loop {
            let first = step == 15;
            let near_top = jumped.is_some_and(|j| step > j + 4)
                && second.is_none()
                && !body.on_ground
                && body.vel.1 > -120.0;
            if near_top {
                second = Some(step);
            }
            let controls = Controls {
                jump_pressed: first || near_top,
                jump_held: (15..30).contains(&step) || second.is_some_and(|s| step < s + 12),
                ..Controls::default()
            };
            if first {
                jumped = Some(step);
            }
            let was_on_ground = body.on_ground;
            body.step(&controls, Powers::ALL, &tuning, &solids, DT);
            airborne = if body.on_ground {
                None
            } else {
                Some(airborne.unwrap_or(0.0) + DT)
            };
            if body.on_ground && !was_on_ground && second.is_some() {
                landing = 1.0;
                landed = Some(step);
            }
            landing = (landing - DT / 0.35).max(0.0);
            let motion = figure::Motion {
                phase: 0.0,
                walking: 0.0,
                pace: 0.0,
                urge: 0.0,
                airborne,
                rise: (body.vel.1 / tuning.jump_speed()).clamp(-1.0, 1.0),
                landing: if landing > 0.0 {
                    engine_core::math::sin(std::f64::consts::PI * (1.0 - landing))
                } else {
                    0.0
                },
                cling: 0.0,
                dash: 0.0,
                glide: 0.0,
                time: 0.0,
            };
            let mut pose = figure::pose(&skeleton, &motion);
            let feet = body.pos().1 + HERO_SIZE.1;
            let mut root = Affine2::at(0.0, feet);
            root.scale = (HERO_SCALE, HERO_SCALE);
            clothes.step(&skeleton, &mut pose, root.matrix(), DT, (0.0, 0.0));
            // The lantern, larger at its handle, as the vignette draws it.
            pose.local[figure::RIG.index("lantern")].scale = (LANTERN_SIZE, LANTERN_SIZE);
            if round == 1 {
                out.push(Sampled {
                    pose,
                    height: floor as f64 - feet,
                });
            }
            step += 1;
            if landed.is_some_and(|l| step > l + 36) {
                break;
            }
        }
    }
    out
}

fn keys<T: Clone>(values: impl Iterator<Item = T>) -> Vec<Key<T>> {
    values
        .enumerate()
        .map(|(i, value)| Key {
            time: i as f64 * DT,
            value,
            ease: Ease::Linear,
        })
        .collect()
}

/// The page's looping clip and its length: every bone's pose a step through [`double_jump`], the
/// root raised by the feet's height scaled so the highest point is [`PEAK`].
pub fn double_jump_clip() -> (f64, BoneClip) {
    let samples = double_jump();
    let skeleton = figure::RIG.skeleton();
    let top = samples.iter().map(|s| s.height).fold(0.0, f64::max);
    let lift = if top > 0.0 { PEAK / top } else { 0.0 };
    let tracks = (0..skeleton.bones().len())
        .map(|bone| {
            let root = skeleton.bones()[bone].parent.is_none();
            let local = |s: &Sampled| {
                let mut t = s.pose.local[bone];
                if root {
                    t.translation.1 -= s.height * lift;
                }
                t
            };
            BoneTrack {
                bone,
                rotation: Some(Track::new(keys(samples.iter().map(|s| local(s).rotation)))),
                translation: Some(Track::new(keys(
                    samples.iter().map(|s| local(s).translation),
                ))),
                scale: Some(Track::new(keys(samples.iter().map(|s| local(s).scale)))),
            }
        })
        .collect();
    (samples.len() as f64 * DT, BoneClip { tracks })
}

/// The wanderer as a figure looping `clip` (the page's only).
fn wanderer(clip: &str) -> Result<Figure, String> {
    if clip != CLIP {
        return Err(format!(
            "the wanderer's page figure has no clip `{clip}` (only `{CLIP}`)"
        ));
    }
    let (length, bones) = double_jump_clip();
    Figure::new(
        vec![View {
            rig: figure::RIG.clone(),
            clips: vec![ViewClip::looping(CLIP, length, bones)],
        }],
        CLIP,
    )
}

/// The double jump's page, as read from its file.
pub fn page_doc() -> PageDoc {
    PageDoc::read(crate::data::text("page/double-jump"))
        .unwrap_or_else(|e| panic!("data/pages/double-jump.page.toml: {e}"))
}

fn sizes(name: &str) -> Option<(f64, f64)> {
    (name == CARD).then_some((CARD_TEXELS.0 as f64, CARD_TEXELS.1 as f64))
}

/// Loads the jump's caps, keyboard's and pad's, as [`mesh_of`] names them.
pub fn load(gpu: &Gpu, renderer: &mut Renderer) -> Result<(), String> {
    let mut map = ActionMap::new();
    bind(&mut map);
    let size = page_doc().glyph.size;
    for device in [Device::Keyboard, Device::Gamepad] {
        if let Some(button) = button_for(&map, Action::Jump, device)
            && let Some((shape, _)) = fallback(button, size)
        {
            renderer.add_shape(gpu, mesh_of(device), shape)?;
        }
    }
    Ok(())
}

/// The pictured pages in play: the double jump's, while the try-out is on and it hasn't been
/// used.
pub struct Pages {
    page: Option<Page>,
    map: ActionMap<Action>,
}

impl Pages {
    /// The pages in `scene`: the double jump's open when `tryout`, none otherwise.
    pub fn new(scene: &mut Scene, tryout: bool) -> Pages {
        let mut map = ActionMap::new();
        bind(&mut map);
        let page = tryout.then(|| {
            let mut figures = Figures::new();
            figures.add("wanderer", wanderer);
            let mut page = Page::build(
                &page_doc(),
                scene,
                &crate::textures::REGISTRY,
                sizes,
                &figures,
                AT,
                LAYER,
            )
            .unwrap_or_else(|e| panic!("data/pages/double-jump.page.toml: {e}"));
            page.open();
            page
        });
        Pages { page, map }
    }

    /// The double jump's page, if it is in play.
    pub fn page(&self) -> Option<&Page> {
        self.page.as_ref()
    }

    /// One step of `dt` seconds: the page folds away once the double jump is used, and shows the
    /// jump's button for the device used last.
    pub fn step(
        &mut self,
        scene: &mut Scene,
        input: &InputFrame<Action>,
        dt: f64,
        double_jumped: bool,
    ) {
        let Some(page) = &mut self.page else {
            return;
        };
        if double_jumped {
            page.close();
        }
        let map = &self.map;
        page.follow(
            scene,
            input.last_device(),
            |device| button_for(map, Action::Jump, device),
            &crate::textures::REGISTRY,
            sizes,
            mesh_of,
        );
        page.step(scene, dt);
    }
}
