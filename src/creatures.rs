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

/// Part `$id` of character rig `$rig`, embedded, as [`creature_art!`] but under `masters/character/`.
macro_rules! npc_art {
    ($rig:literal, $id:literal, $picture:literal) => {
        crate::cutout::PartArt::new(
            $id,
            &include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/", $picture))[..],
            &include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/rigs/", $rig, "-", $id, ".mask.png"))[..],
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/masters/character/", $rig, "-", $id, ".prov.toml")),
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

/// The fellow lamplighter's rig (rigid pieces, art round 16; keyed only where its fills' ground shows and no paint is paper-pale).
pub static LAMPLIGHTER: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "fellow-lamplighter",
        (422.0, 973.0),
        7_700,
        vec![RigFile::new(
            rig_file!("fellow-lamplighter"),
            vec![
                npc_art!("fellow-lamplighter", "head", "masters/character/lf-fellow-lamplighter-head-fill-1.png"),
                npc_art!("fellow-lamplighter", "body", "masters/character/lf-fellow-lamplighter-body-fill-1.png").keying_ground(),
                npc_art!("fellow-lamplighter", "cloak-upper", "masters/character/lf-fellow-lamplighter-cloak-upper-fill-1.png"),
                npc_art!("fellow-lamplighter", "cloak-lower", "masters/character/lf-fellow-lamplighter-cloak-lower-fill-1.png"),
                npc_art!("fellow-lamplighter", "satchel", "masters/character/lf-fellow-lamplighter-satchel-fill-1.png"),
                npc_art!("fellow-lamplighter", "near-arm", "masters/character/fellow-lamplighter-near-arm-1.png"),
                npc_art!("fellow-lamplighter", "lantern", "masters/character/lf-fellow-lamplighter-lantern-fill-1.png"),
                npc_art!("fellow-lamplighter", "far-arm", "masters/character/lf-fellow-lamplighter-far-arm-fill-1.png"),
                npc_art!("fellow-lamplighter", "stick", "masters/character/lf-fellow-lamplighter-stick-fill-1.png").keying_ground(),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the fellow lamplighter's rig: {e}"))
});

/// The peddler round's rig (rigid pieces, art round 16; keyed only where its fills' ground shows and no paint is paper-pale).
pub static PEDDLER: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "peddler-round",
        (576.0, 783.0),
        7_730,
        vec![RigFile::new(
            rig_file!("peddler-round"),
            vec![
                npc_art!("peddler-round", "body", "masters/character/lf-peddler-round-body-fill-1.png"),
                npc_art!("peddler-round", "near-hand", "masters/character/peddler-round-near-hand-1.png"),
                npc_art!("peddler-round", "far-hand", "masters/character/lf-peddler-round-far-hand-fill-1.png"),
                npc_art!("peddler-round", "near-leg", "masters/character/peddler-round-near-leg-1.png"),
                npc_art!("peddler-round", "far-leg", "masters/character/lf-peddler-round-far-leg-fill-1.png"),
                npc_art!("peddler-round", "pack", "masters/character/lf-peddler-round-pack-fill-1.png"),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the peddler round's rig: {e}"))
});

/// The forest mouse's rig (rigid pieces, art round 16; keyed only where its fills' ground shows and no paint is paper-pale).
pub static MOUSE: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "forest-mouse",
        (563.0, 915.0),
        7_760,
        vec![RigFile::new(
            rig_file!("forest-mouse"),
            vec![
                npc_art!("forest-mouse", "body", "masters/character/lf-forest-mouse-body-fill-1.png"),
                npc_art!("forest-mouse", "head", "masters/character/lf-forest-mouse-head-fill-1.png"),
                npc_art!("forest-mouse", "twigs", "masters/character/forest-mouse-twigs-1.png"),
                npc_art!("forest-mouse", "near-leg", "masters/character/lf-forest-mouse-near-leg-fill-1.png").keying_ground(),
                npc_art!("forest-mouse", "far-leg", "masters/character/lf-forest-mouse-far-leg-fill-1.png").keying_ground(),
                npc_art!("forest-mouse", "tail", "masters/character/lf-forest-mouse-tail-fill-1.png"),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the forest mouse's rig: {e}"))
});

/// The forest snail's rig (rigid pieces, art round 16; keyed only where its fills' ground shows and no paint is paper-pale).
pub static SNAIL: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "forest-snail",
        (474.0, 691.0),
        7_790,
        vec![RigFile::new(
            rig_file!("forest-snail"),
            vec![
                npc_art!("forest-snail", "foot", "masters/character/lf-forest-snail-foot-fill-1.png"),
                npc_art!("forest-snail", "shell", "masters/character/forest-snail-shell-1.png"),
                npc_art!("forest-snail", "head", "masters/character/forest-snail-head-1.png"),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the forest snail's rig: {e}"))
});

/// The forest bird's rig (rigid pieces, art round 16; keyed only where its fills' ground shows and no paint is paper-pale).
pub static BIRD: LazyLock<Rig> = LazyLock::new(|| {
    Rig::read(
        "forest-bird",
        (570.0, 819.0),
        7_820,
        vec![RigFile::new(
            rig_file!("forest-bird"),
            vec![
                npc_art!("forest-bird", "body", "masters/character/lf-forest-bird-body-fill-1.png"),
                npc_art!("forest-bird", "head", "masters/character/lf-forest-bird-head-fill-1.png"),
                npc_art!("forest-bird", "wing", "masters/character/forest-bird-wing-1.png"),
                npc_art!("forest-bird", "tail", "masters/character/lf-forest-bird-tail-fill-1.png"),
                npc_art!("forest-bird", "near-leg", "masters/character/lf-forest-bird-near-leg-fill-1.png").keying_ground(),
                npc_art!("forest-bird", "far-leg", "masters/character/lf-forest-bird-far-leg-fill-1.png").keying_ground(),
            ],
        )],
    )
    .unwrap_or_else(|e| panic!("the forest bird's rig: {e}"))
});

/// Every creature, in the order the preview shows them.
pub fn all() -> [Creature; 10] {
    [
        Creature { id: "inkcap-toad", rig: &TOAD, textures: 7_400 },
        Creature { id: "paper-moth", rig: &MOTH, textures: 7_430 },
        Creature { id: "root-crawler", rig: &CRAWLER, textures: 7_460 },
        Creature { id: "spore-puffer", rig: &PUFFER, textures: 7_490 },
        Creature { id: "shade-wisp", rig: &WISP, textures: 7_520 },
        Creature { id: "fellow-lamplighter", rig: &LAMPLIGHTER, textures: 7_700 },
        Creature { id: "peddler-round", rig: &PEDDLER, textures: 7_730 },
        Creature { id: "forest-mouse", rig: &MOUSE, textures: 7_760 },
        Creature { id: "forest-snail", rig: &SNAIL, textures: 7_790 },
        Creature { id: "forest-bird", rig: &BIRD, textures: 7_820 },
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
        "fellow-lamplighter" => {
            // Breathing; at 1 s he lifts his lantern to show it (a hint), then nods.
            let show = smooth((t - 1.0) / 0.5) * (1.0 - smooth((t - 2.6) / 0.5));
            turn(&mut pose, "near-arm", -0.45 * show + 0.02 * sin(TAU * t / 3.0));
            turn(&mut pose, "lantern", 0.4 * show + 0.08 * sin(TAU * 1.3 * t));
            turn(&mut pose, "head", 0.05 * sin(TAU * t / 3.0) - 0.08 * smooth((t - 2.8) / 0.3) * (1.0 - smooth((t - 3.3) / 0.3)));
            turn(&mut pose, "cloak-lower", 0.03 * sin(TAU * t / 2.0));
            turn(&mut pose, "satchel", 0.04 * sin(TAU * t / 2.4));
        }
        "peddler-round" => {
            // A bouncy haggle: bobbing, both hands waving, the pack wobbling behind.
            lift = 14.0 * sin(TAU * 2.0 * t).abs();
            turn(&mut pose, "near-hand", 0.5 * sin(TAU * 1.5 * t));
            turn(&mut pose, "far-hand", -0.5 * sin(TAU * 1.5 * t + 1.0));
            turn(&mut pose, "pack", 0.06 * sin(TAU * 2.0 * t - 0.8));
            turn(&mut pose, "body", 0.04 * sin(TAU * 1.0 * t));
        }
        "forest-mouse" => {
            // Twitching its head and tail, shifting from foot to foot.
            turn(&mut pose, "head", 0.08 * sin(TAU * 3.0 * t) * (sin(TAU * 0.4 * t)).max(0.0));
            turn(&mut pose, "tail", 0.15 * sin(TAU * 0.8 * t));
            turn(&mut pose, "near-leg", 0.1 * sin(TAU * 0.7 * t));
            turn(&mut pose, "far-leg", -0.1 * sin(TAU * 0.7 * t));
            turn(&mut pose, "twigs", 0.04 * sin(TAU * 0.7 * t + 0.5));
        }
        "forest-snail" => {
            // Creeping: the head reaching and drawing in, the shell rocking.
            turn(&mut pose, "head", 0.1 * sin(TAU * 0.5 * t));
            turn(&mut pose, "shell", 0.04 * sin(TAU * 0.5 * t - 1.0));
        }
        "forest-bird" => {
            // Hops at 0.5 and 1.0 s, a peck at 2 s, the tail flicking.
            let hop = |a: f64| { let u = ((t - a) / 0.3).clamp(0.0, 1.0); if u > 0.0 && u < 1.0 { 4.0 * u * (1.0 - u) } else { 0.0 } };
            lift = 70.0 * (hop(0.5) + hop(1.0));
            turn(&mut pose, "head", 0.4 * smooth((t - 2.0) / 0.15) * (1.0 - smooth((t - 2.3) / 0.2)));
            turn(&mut pose, "tail", 0.2 * sin(TAU * 3.0 * t) * (1.0 - smooth((t - 1.4) / 0.3)));
            turn(&mut pose, "wing", -0.15 * (hop(0.5) + hop(1.0)));
            turn(&mut pose, "near-leg", 0.25 * (hop(0.5) + hop(1.0)));
            turn(&mut pose, "far-leg", 0.25 * (hop(0.5) + hop(1.0)));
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
