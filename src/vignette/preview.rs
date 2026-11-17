//! The art preview (`DECISIONS.md`, 2026-11-17, "The art session, round 5"): with
//! `LANTERNFOLD_PREVIEW=1`, the art session's kept pictures are placed in the first room beside
//! the bar test's art, at a size and depth, with the same paper rim, shadow and fold, so they can be
//! judged in the game's own renderer (`lanternfold-shots <folder> stills`). Without it the room is
//! as it was. The sizes and places here are the builder's, for looking only: each asset's real size
//! is the owner's to approve in `art/manifest.toml`.

use super::{
    Card, FLOOR, HERO_LAYER, MID_DEPTH, MID_LAYER, Piece, START, TEXTURES, add_card, card_scale,
    card_y, placed, sprite,
};
use engine_render::scene::{Scene, TextureId};

/// Whether the preview is on.
pub fn on() -> bool {
    std::env::var("LANTERNFOLD_PREVIEW").is_ok_and(|v| v == "1")
}

/// Where a previewed picture stands.
#[derive(Clone, Copy)]
enum Stand {
    /// On the playfield, its base at the floor, `x` along it, `height` tall in world units.
    Floor { x: f64, height: f64, layer: i32 },
    /// In the air on the playfield, its middle at (`x`, `y`), `height` tall.
    Air { x: f64, y: f64, height: f64, layer: i32 },
    /// On the mid card (800 behind), its base at screen y `feet`, `height` tall on the card.
    Mid { x: f64, feet: f64, height: f64 },
}

/// The previewed pictures, their opaque boxes and where each stands. Texture ids from
/// `TEXTURES + 200`, clear of the backdrop's (`+ 20` to `+ 42`, their shadows `+ 100` more).
const SHOWN: [(Piece, Stand); 5] = [
    (
        Piece {
            texture: TextureId(TEXTURES + 200),
            png: art!("masters/creature/lf-paper-moth-1.png"),
            bbox: (215.0, 158.0, 903.0, 828.0),
        },
        Stand::Air {
            x: START.0 + 330.0,
            y: FLOOR - 230.0,
            height: 46.0,
            layer: HERO_LAYER + 5,
        },
    ),
    (
        // Tallow's kept picture, whole and unrigged, beside the bar test's wanderer at the
        // wanderer's height (`HERO_SIZE`, 120 tall at 0.14 of its master).
        Piece {
            texture: TextureId(TEXTURES + 201),
            png: art!("masters/character/lf-tallow-cloak-1.png"),
            bbox: (134.0, 58.0, 684.0, 968.0),
        },
        Stand::Floor {
            x: START.0 + 140.0,
            height: 127.0,
            layer: HERO_LAYER - 5,
        },
    ),
    (
        // The save shrine, unlit, on the floor ahead of the start, about twice the wanderer's height.
        Piece {
            texture: TextureId(TEXTURES + 202),
            png: art!("masters/prop/lf-shrine-1.png"),
            bbox: (261.0, 58.0, 774.0, 919.0),
        },
        Stand::Floor {
            x: START.0 + 640.0,
            height: 230.0,
            layer: HERO_LAYER - 10,
        },
    ),
    (
        // The Roots Below's two root walls, on the mid card among the trunks: chapter 2's art in
        // chapter 1's room, for comparing the style only.
        Piece {
            texture: TextureId(TEXTURES + 203),
            png: art!("masters/backdrop/lf-root-wall-1.png"),
            bbox: (342.0, 63.0, 991.0, 718.0),
        },
        Stand::Mid {
            x: 640.0,
            feet: 1000.0,
            height: 330.0,
        },
    ),
    (
        Piece {
            texture: TextureId(TEXTURES + 204),
            png: art!("masters/backdrop/lf-root-wall-2.png"),
            bbox: (299.0, 78.0, 1055.0, 679.0),
        },
        Stand::Mid {
            x: 1500.0,
            feet: 1000.0,
            height: 300.0,
        },
    ),
];

/// Every previewed texture and its picture.
pub fn pieces() -> Vec<(TextureId, &'static [u8])> {
    if !on() {
        return Vec::new();
    }
    SHOWN.iter().map(|(p, _)| (p.texture, p.png)).collect()
}

/// Whether `id` is a previewed picture (all are cut as paper).
pub fn papered(id: TextureId) -> bool {
    SHOWN.iter().any(|(p, _)| p.texture == id)
}

/// Adds the previewed pictures to the scene; the ones on a card fold up like its scenery.
pub fn place(scene: &mut Scene, cards: &mut Vec<Card>) {
    if !on() {
        return;
    }
    for (p, stand) in &SHOWN {
        let (x0, y0, x1, y1) = p.bbox;
        let source = (x0, y0, x1 - x0, y1 - y0);
        let scale = |height: f64| height / (y1 - y0);
        match *stand {
            Stand::Floor { x, height, layer } => {
                let s = scale(height);
                let hinge = (x, FLOOR);
                let (node, shadow) = add_card(
                    scene,
                    layer,
                    sprite(p.texture, source, (0.5, 1.0)),
                    placed(hinge, s, false),
                );
                cards.push(Card {
                    node,
                    shadow,
                    hinge,
                    scale: s,
                    card: 1.0,
                    half: (x1 - x0) * s * 0.5,
                    mirror: false,
                    folds: false,
                });
            }
            Stand::Air {
                x,
                y,
                height,
                layer,
            } => {
                add_card(
                    scene,
                    layer,
                    sprite(p.texture, source, (0.5, 0.5)),
                    placed((x, y), scale(height), false),
                );
            }
            Stand::Mid { x, feet, height } => {
                let c = card_scale(MID_DEPTH);
                let s = scale(height) / c;
                let hinge = (x, card_y(feet, c));
                let (node, shadow) = add_card(
                    scene,
                    MID_LAYER + 10,
                    sprite(p.texture, source, (0.5, 1.0)),
                    placed(hinge, s, false),
                );
                cards.push(Card {
                    node,
                    shadow,
                    hinge,
                    scale: s,
                    card: c,
                    half: (x1 - x0) * s * 0.5,
                    mirror: false,
                    folds: true,
                });
            }
        }
    }
}
