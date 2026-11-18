//! The robed guardian, rigged (lanternfold `DECISIONS.md`, 2026-11-18, "The art session", rounds 13
//! to 15): his base body rigged like a person and his robe, hood, sleeves and lining cut from his
//! robed picture and hung on it, as Tallow's were, with a sketched motion for looking at them move
//! in the art preview (`lanternfold-shots <folder> guardian`): breathing, the open-hand gesture of
//! his first picture, and a strike of his lantern pole, the robe swinging as cloth. The motion is
//! the builder's sketch for judging the cuts and fills; his attacks are still the owner's to set.
//! He faces left.

use crate::cutout::{Rig, RigFile, part_art, rig_file};
use engine_core::math::sin;
use engine_core::secondary::{Chain, Settings};
use engine_core::skeleton::{Pose, Skeleton};
use engine_core::transform::Affine;
use std::f64::consts::TAU;
use std::sync::LazyLock;

/// The ground point under him in the master's pixels: the rig's root.
pub const ROOT: (f64, f64) = (575.0, 965.0);
/// The first texture id his parts use.
pub const TEXTURES: u32 = 7_600;

/// Draw order, back to front: the far leg and the pole arm behind his body, the pole behind the
/// hand that grips it and the far sleeve over that arm, the body, its near arm behind the robe, the
/// head, the lining at his back, the robe's bands from the hem up, the hood, and the near sleeve
/// and hand in front.
pub const DRAW: [&str; 22] = [
    "far-thigh",
    "far-shin",
    "far-foot",
    "far-upper-arm",
    "pole",
    "far-forearm",
    "far-sleeve",
    "torso",
    "near-thigh",
    "near-shin",
    "near-foot",
    "near-upper-arm",
    "near-forearm",
    "head",
    "lining",
    "robe-hem",
    "robe-mid",
    "robe-top",
    "hood",
    "sleeve-upper",
    "sleeve-lower",
    "near-hand",
];

/// His rig: the parts of his body and clothes rig files, each with its picture, parent before
/// child. The body's fills are keyed (their ground grey cleared), but not the far forearm's, whose
/// pale hand keying would take, nor the clothes', whose pale robe it would.
pub static RIG: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "guardian",
        ROOT,
        TEXTURES,
        vec![
            RigFile::new(
                rig_file!("guardian-body"),
                vec![
                    part_art!("guardian-body", "torso", "masters/character/lf-guardian-body-torso-fill-1.png")
                    .keying_ground(),
                    part_art!("guardian-body", "head", "masters/character/guardian-body-head-1.png"),
                    part_art!("guardian-body", "near-thigh", "masters/character/lf-guardian-body-near-thigh-fill-1.png")
                    .keying_ground(),
                    part_art!("guardian-body", "near-shin", "masters/character/lf-guardian-body-near-shin-fill-1.png")
                    .keying_ground(),
                    part_art!("guardian-body", "near-foot", "masters/character/guardian-body-near-foot-1.png"),
                    part_art!("guardian-body", "far-thigh", "masters/character/lf-guardian-body-far-thigh-fill-1.png")
                    .keying_ground(),
                    part_art!("guardian-body", "far-shin", "masters/character/lf-guardian-body-far-shin-fill-1.png")
                    .keying_ground(),
                    part_art!("guardian-body", "far-foot", "masters/character/lf-guardian-body-far-foot-fill-1.png")
                    .keying_ground(),
                    part_art!("guardian-body", "near-upper-arm", "masters/character/lf-guardian-body-near-upper-arm-fill-1.png")
                    .keying_ground(),
                    part_art!("guardian-body", "near-forearm", "masters/character/guardian-body-near-forearm-1.png"),
                    part_art!("guardian-body", "far-upper-arm", "masters/character/lf-guardian-body-far-upper-arm-fill-1.png")
                    .keying_ground(),
                    part_art!("guardian-body", "far-forearm", "masters/character/lf-guardian-body-far-forearm-fill-1.png"),
                    part_art!("guardian-body", "pole", "masters/character/lf-guardian-body-pole-fill-1.png")
                    .keying_ground(),
                ],
            ),
            RigFile::new(
                rig_file!("guardian-clothes"),
                vec![
                    part_art!("guardian-clothes", "hood", "masters/character/lf-guardian-clothes-hood-fill-1.png"),
                    part_art!("guardian-clothes", "robe-top", "masters/character/lf-guardian-clothes-robe-top-fill-1.png"),
                    part_art!("guardian-clothes", "robe-mid", "masters/character/lf-guardian-clothes-robe-mid-fill-1.png"),
                    part_art!("guardian-clothes", "robe-hem", "masters/character/lf-guardian-clothes-robe-hem-fill-1.png"),
                    part_art!("guardian-clothes", "lining", "masters/character/lf-guardian-clothes-lining-fill-1.png"),
                    part_art!("guardian-clothes", "sleeve-upper", "masters/character/lf-guardian-clothes-sleeve-upper-fill-1.png"),
                    part_art!("guardian-clothes", "sleeve-lower", "masters/character/lf-guardian-clothes-sleeve-lower-fill-1.png"),
                    part_art!("guardian-clothes", "near-hand", "masters/character/guardian-clothes-near-hand-1.png"),
                    part_art!("guardian-clothes", "far-sleeve", "masters/character/lf-guardian-clothes-far-sleeve-fill-1.png"),
                ],
            ),
        ],
    )
    .and_then(|rig| rig.with_draw(&DRAW))
    .unwrap_or_else(|e| panic!("the guardian's rig: {e}"))
});

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A bump from 0 up to 1 and back over `[a, b]`, easing in and out.
fn bump(t: f64, a: f64, b: f64) -> f64 {
    let m = (a + b) * 0.5;
    smooth((t - a) / (m - a)) * (1.0 - smooth((t - m) / (b - m)))
}

/// His pose at `t` seconds (a six-second loop), and how far forward (toward `-x`) he has stepped
/// in the master's pixels.
pub fn pose(skeleton: &Skeleton, t: f64) -> (Pose, f64) {
    let mut pose = skeleton.setup_pose();
    let i = |id: &str| RIG.index(id);
    let t = t.rem_euclid(6.0);
    let breath = sin(TAU * t / 3.2);
    // The open hand: 1.5 to 3.3 s, the near arm lifted out behind him, palm up.
    let open = bump(t, 1.5, 3.3);
    // The strike: the pole raised 4 to 4.6 s, brought down by 4.85 s, held, and recovered by 5.8 s.
    let raise = smooth((t - 4.0) / 0.6) * (1.0 - smooth((t - 4.6) / 0.25));
    let strike = smooth((t - 4.6) / 0.25) * (1.0 - smooth((t - 5.2) / 0.6));
    pose.local[i("torso")].translation.1 += 3.0 * breath + 25.0 * strike;
    pose.local[i("torso")].rotation = 0.01 * breath + 0.05 * raise - 0.12 * strike;
    pose.local[i("head")].rotation = -0.02 * breath - 0.04 * raise + 0.08 * strike;
    pose.local[i("near-upper-arm")].rotation = -0.9 * open + 0.15 * strike;
    pose.local[i("near-forearm")].rotation = -0.5 * open;
    pose.local[i("far-upper-arm")].rotation = 0.02 * breath - 0.55 * raise + 0.35 * strike;
    pose.local[i("far-forearm")].rotation = -0.25 * raise + 0.2 * strike;
    // The knees give into the strike.
    pose.local[i("near-thigh")].rotation = 0.18 * strike;
    pose.local[i("near-shin")].rotation = -0.3 * strike;
    pose.local[i("far-thigh")].rotation = -0.12 * strike;
    pose.local[i("far-shin")].rotation = 0.22 * strike;
    (pose, 60.0 * smooth((t - 4.4) / 0.5) * (1.0 - smooth((t - 5.3) / 0.6)))
}

/// Gravity on his robe in the master's pixels a second squared, as Tallow's.
pub const CLOTH_GRAVITY: f64 = 24_000.0;

/// His robe in motion: a secondary-motion chain each for the robe's lower bands, the lining and the
/// hood.
pub struct Robe {
    chains: Vec<Chain>,
}

impl Robe {
    /// The robe on `skeleton` (his), for a world in which he is drawn at `scale`.
    pub fn new(skeleton: &Skeleton, scale: f64) -> Robe {
        let index = |id: &str| RIG.index(id);
        let pivot = |id: &str| RIG.part(id).1.pivot;
        let tip = |id: &str, to: (f64, f64)| (to.0 - pivot(id).0, to.1 - pivot(id).1);
        let gravity = (0.0, CLOTH_GRAVITY * scale);
        let chain = |bones: &[&str], end: (f64, f64), settings: Settings| {
            Chain::new(
                skeleton,
                bones.iter().map(|b| index(b)).collect(),
                tip(bones[bones.len() - 1], end),
                Settings {
                    gravity,
                    ..settings
                },
            )
            .expect("the robe's chains run parent to child")
        };
        let chains = vec![
            chain(
                &["robe-mid", "robe-hem"],
                (600.0, 935.0),
                Settings {
                    stiffness: 0.08,
                    damping: 0.1,
                    limit: Some(0.5),
                    ..Settings::default()
                },
            ),
            chain(
                &["lining"],
                (720.0, 777.0),
                Settings {
                    stiffness: 0.05,
                    damping: 0.1,
                    limit: Some(0.7),
                    ..Settings::default()
                },
            ),
            chain(
                &["hood"],
                (650.0, 270.0),
                Settings {
                    stiffness: 0.5,
                    damping: 0.2,
                    limit: Some(0.1),
                    ..Settings::default()
                },
            ),
        ];
        Robe { chains }
    }

    /// One step over `pose` (already posed by [`pose`]) under `root`, his map into the world.
    pub fn step(&mut self, skeleton: &Skeleton, pose: &mut Pose, root: Affine, dt: f64) {
        for chain in &mut self.chains {
            chain.step(skeleton, pose, root, dt, (0.0, 0.0));
        }
    }
}
