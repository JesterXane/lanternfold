//! The art session's kept creatures, rigged (lanternfold `DECISIONS.md`, 2026-11-17 and 18, "The
//! art session"): each read from its rig file (`art/rigs/<id>.rig.toml`), its parts' latest cuts
//! and the builder's fills, with a simple motion for looking at them move in the art preview
//! (`lanternfold-shots <folder> creatures`). The motions are the builder's sketches for judging
//! the cuts and fills, not the game's: the moth flutters, the toad breathes, hops and shrinks into
//! its cap, the crawler ripples, the puffer swells and bursts, the wisp drifts.

use crate::cutout::{Rig, RigFile, rig_file};
use engine_core::math::sin;
use engine_core::skeleton::{Pose, Skeleton};
use std::f64::consts::TAU;
use std::sync::LazyLock;

/// Part `$id` of creature rig `$rig`, embedded: the picture named (under `art/`), the cutter's
/// mask and the part's log (under `masters/creature/`).
macro_rules! creature_art {
    ($rig:literal, $id:literal, $picture:literal) => {
        crate::cutout::PartArt::new(
            $id,
            &include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/", $picture))[..],
            &include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/rigs/", $rig, "-", $id, ".mask.png"))[..],
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/masters/creature/", $rig, "-", $id, ".prov.toml")),
        )
    };
}

/// A creature: its rig file's id, its rig, and its texture ids' start.
pub struct Creature {
    pub id: &'static str,
    pub rig: &'static LazyLock<Rig>,
    pub textures: u32,
}

/// The inkcap toad's rig (not keyed: its pale paint is near the paper's colour).
pub static TOAD: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "inkcap-toad",
        (512.0, 930.0),
        7_400,
        vec![RigFile::new(
            rig_file!("inkcap-toad"),
            vec![
                creature_art!("inkcap-toad", "body", "masters/creature/lf-inkcap-toad-body-fill-1.png"),
                creature_art!("inkcap-toad", "head", "masters/creature/inkcap-toad-head-3.png"),
                creature_art!("inkcap-toad", "cap", "masters/creature/lf-inkcap-toad-cap-fill-1.png"),
                creature_art!("inkcap-toad", "near-front-leg", "masters/creature/inkcap-toad-near-front-leg-3.png"),
                creature_art!("inkcap-toad", "near-hind-leg", "masters/creature/lf-inkcap-toad-near-hind-leg-fill-1.png"),
                creature_art!("inkcap-toad", "far-front-leg", "masters/creature/lf-inkcap-toad-far-front-leg-fill-1.png"),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the inkcap toad's rig: {e}"))
});

/// The paper moth's rig (not keyed: its pale paint is near the paper's colour).
pub static MOTH: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "paper-moth",
        (560.0, 828.0),
        7_430,
        vec![RigFile::new(
            rig_file!("paper-moth"),
            vec![
                creature_art!("paper-moth", "body", "masters/creature/paper-moth-body-3.png"),
                creature_art!("paper-moth", "near-forewing", "masters/creature/lf-paper-moth-near-forewing-fill-1.png"),
                creature_art!("paper-moth", "near-hindwing", "masters/creature/lf-paper-moth-near-hindwing-fill-1.png"),
                creature_art!("paper-moth", "far-wing", "masters/creature/lf-paper-moth-far-wing-fill-1.png"),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the paper moth's rig: {e}"))
});

/// The root crawler's rig (its fills keyed: the hidden legs' shapes were left ground grey).
pub static CRAWLER: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "root-crawler",
        (528.0, 740.0),
        7_460,
        vec![RigFile::new(
            rig_file!("root-crawler"),
            vec![
                creature_art!("root-crawler", "head", "masters/creature/root-crawler-head-4.png"),
                creature_art!("root-crawler", "segment-4", "masters/creature/lf-root-crawler-segment-4-fill-1.png").keying_ground(),
                creature_art!("root-crawler", "segment-3", "masters/creature/lf-root-crawler-segment-3-fill-1.png").keying_ground(),
                creature_art!("root-crawler", "segment-2", "masters/creature/lf-root-crawler-segment-2-fill-1.png").keying_ground(),
                creature_art!("root-crawler", "tail", "masters/creature/lf-root-crawler-tail-fill-1.png").keying_ground(),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the root crawler's rig: {e}"))
});

/// The spore puffer's rig (not keyed: its pale paint is near the paper's colour).
pub static PUFFER: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "spore-puffer",
        (512.0, 845.0),
        7_490,
        vec![RigFile::new(
            rig_file!("spore-puffer"),
            vec![
                creature_art!("spore-puffer", "body", "masters/creature/lf-spore-puffer-body-fill-1.png"),
                creature_art!("spore-puffer", "cap", "masters/creature/spore-puffer-cap-3.png"),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the spore puffer's rig: {e}"))
});

/// The shade wisp's rig (not keyed: its pale paint is near the paper's colour).
pub static WISP: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "shade-wisp",
        (546.0, 792.0),
        7_520,
        vec![RigFile::new(
            rig_file!("shade-wisp"),
            vec![
                creature_art!("shade-wisp", "head", "masters/creature/shade-wisp-head-3.png"),
                creature_art!("shade-wisp", "tail-near", "masters/creature/lf-shade-wisp-tail-near-fill-1.png").keying_ground(),
                creature_art!("shade-wisp", "tail-far", "masters/creature/lf-shade-wisp-tail-far-fill-1.png").keying_ground(),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the shade wisp's rig: {e}"))
});

/// Every creature, in the order the preview shows them.
pub fn all() -> [Creature; 5] {
    [
        Creature { id: "inkcap-toad", rig: &TOAD, textures: 7_400 },
        Creature { id: "paper-moth", rig: &MOTH, textures: 7_430 },
        Creature { id: "root-crawler", rig: &CRAWLER, textures: 7_460 },
        Creature { id: "spore-puffer", rig: &PUFFER, textures: 7_490 },
        Creature { id: "shade-wisp", rig: &WISP, textures: 7_520 },
    ]
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `creature`'s pose at `t` seconds, and how far its root rises (master pixels).
pub fn pose(creature: &Creature, skeleton: &Skeleton, t: f64) -> (Pose, f64) {
    let rig: &Rig = creature.rig;
    let mut pose = skeleton.setup_pose();
    let turn = |pose: &mut Pose, id: &str, r: f64| pose.local[rig.index(id)].rotation = r;
    let mut lift = 0.0;
    match creature.id {
        "paper-moth" => {
            let beat = sin(TAU * 5.0 * t);
            turn(&mut pose, "near-forewing", 0.55 * beat);
            turn(&mut pose, "near-hindwing", 0.45 * sin(TAU * 5.0 * t - 0.3));
            turn(&mut pose, "far-wing", -0.35 * beat);
            lift = 30.0 * sin(TAU * 1.2 * t) + 12.0 * beat;
        }
        "inkcap-toad" => {
            // Breathing, a hop at 1 s, shrinking into its cap at 2.5 s and back out by 3.5 s.
            let breath = sin(TAU * t / 1.6);
            let hop = ((t - 1.0) / 0.5).clamp(0.0, 1.0);
            let up = if hop > 0.0 && hop < 1.0 { 4.0 * hop * (1.0 - hop) } else { 0.0 };
            lift = 160.0 * up;
            turn(&mut pose, "near-hind-leg", -0.5 * up);
            turn(&mut pose, "near-front-leg", 0.25 * up);
            turn(&mut pose, "far-front-leg", 0.25 * up);
            turn(&mut pose, "cap", -0.08 * up + 0.02 * breath);
            turn(&mut pose, "head", 0.03 * breath);
            let shrink = smooth((t - 2.5) / 0.3) * (1.0 - smooth((t - 3.3) / 0.4));
            let body = rig.index("body");
            let (sx, sy) = (1.0 + 0.02 * breath - 0.35 * shrink, 1.0 + 0.02 * breath - 0.45 * shrink);
            pose.local[body].scale = (sx, sy);
            // The cap keeps its size: the body draws in under it.
            pose.local[rig.index("cap")].scale = (1.0 / sx, 1.0 / sy);
        }
        "root-crawler" => {
            for (k, id) in ["segment-4", "segment-3", "segment-2", "tail"].iter().enumerate() {
                turn(&mut pose, id, 0.14 * sin(TAU * 1.1 * t - 0.9 * (k as f64 + 1.0)));
            }
            turn(&mut pose, "head", 0.05 * sin(TAU * 1.1 * t));
        }
        "spore-puffer" => {
            // Swelling slowly, then a burst at 3 s.
            let swell = 0.06 * sin(TAU * t / 1.4);
            let burst = smooth((t - 3.0) / 0.25) * (1.0 - smooth((t - 3.3) / 0.5));
            let s = 1.0 + swell + 0.25 * burst;
            pose.local[rig.index("body")].scale = (s, s);
            turn(&mut pose, "cap", 0.04 * sin(TAU * t / 1.4 - 0.6) - 0.1 * burst);
        }
        _ => {
            lift = 40.0 * sin(TAU * 0.6 * t);
            turn(&mut pose, "head", 0.06 * sin(TAU * 0.6 * t - 0.5));
            turn(&mut pose, "tail-near", 0.18 * sin(TAU * 0.8 * t - 1.0));
            turn(&mut pose, "tail-far", 0.3 * sin(TAU * 0.8 * t - 2.0));
        }
    }
    (pose, lift)
}
