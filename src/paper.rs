//! The lantern's paper and light, drawn (`docs/plan.md`, step 4): the folded paper's cards (cream
//! paper, an inked deckled edge, creases), the flare's burst (a flash, a ring of light, streaking
//! sparks and a few flecks of paper), the lantern's "ready" glint, and the first room's try-out
//! pieces. The cards are drawn in code for now, the way the book's page edges are; their painted
//! art comes with the rooms (step 6).

use crate::lantern::{Door, Fold, Kind, Rect};
use engine_render::color::Color;
use engine_render::image::Image;
use engine_render::particles::{Emitter, ParticleArt, Window};
use engine_render::scene::{NodeId, Pass, Rect as Source, Scene, TextureId, Visual};
use engine_render::transform::Transform;
use std::f64::consts::PI;

/// The try-out pieces in the first room, there only while every power is on
/// (`LANTERNFOLD_MOVES=all`), to try the lantern before the rooms that teach it are built: two
/// paper steps up from the floor, a bridge that swings down off the second, and a light-sealed door
/// past the bridge's end, running from the floor up past the top of the view (to `top`, where
/// the room's ceiling is) so there is no way over it. Its seal is at the lantern's height.
/// `floor` is the floor's y.
pub fn tryout(floor: f64, top: f64) -> (Vec<Fold>, Vec<Door>) {
    let folds = vec![
        Fold::new(Rect::new(700.0, floor - 120.0, 160.0, 120.0), Kind::Step),
        Fold::new(Rect::new(900.0, floor - 250.0, 160.0, 250.0), Kind::Step),
        Fold::new(
            Rect::new(1060.0, floor - 250.0, 380.0, 26.0),
            Kind::Bridge(1),
        ),
    ];
    let door = Rect::new(1500.0, top, 70.0, floor - top);
    let doors = vec![Door::new(door, (door.x + door.w * 0.5, floor - 125.0))];
    (folds, doors)
}

/// Which card a piece's art is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Step,
    Bridge,
    /// A light-sealed door, its seal on it.
    Door,
}

impl From<Kind> for Card {
    fn from(kind: Kind) -> Card {
        match kind {
            Kind::Step => Card::Step,
            Kind::Bridge(_) => Card::Bridge,
        }
    }
}

fn hash(x: u32, y: u32, seed: u32) -> f64 {
    let mut h = x
        .wrapping_mul(0x8da6_b343)
        .wrapping_add(y.wrapping_mul(0xd816_3841))
        .wrapping_add(seed.wrapping_mul(0xcb1a_b31f));
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    f64::from(h & 0xffff) / 65535.0
}

/// Smooth value noise, 0 to 1, over cells `cell` wide.
fn smooth(x: u32, y: u32, cell: u32, seed: u32) -> f64 {
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (cx, cy) = (x / cell, y / cell);
    let (fx, fy) = (
        ease(f64::from(x % cell) / f64::from(cell)),
        ease(f64::from(y % cell) / f64::from(cell)),
    );
    let at = |i: u32, j: u32| hash(cx + i, cy + j, seed);
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    top + (bottom - top) * fy
}

/// The paper's cream, and the ink.
const CREAM: [f64; 3] = [240.0, 228.0, 200.0];
const INK: [f64; 3] = [74.0, 54.0, 42.0];
/// The seal's gold.
const GOLD: [f64; 3] = [250.0, 212.0, 128.0];

/// A piece's card, `w` by `h` pixels (a pixel a world unit): cream paper with a faint tooth, its
/// edge deckled and inked by hand (the line's weight wanders), and its own marks: a step's
/// accordion creases, a bridge's lit top face and stitched middle, a door's middle crease and its
/// seal (a gold disc ringed in ink, with eight rays) at `seal` (pixels from its top-left).
pub fn card(w: u32, h: u32, kind: Card, seal: (f64, f64), seed: u32) -> Result<Image, String> {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let edge = f64::from(x.min(w - 1 - x).min(y).min(h - 1 - y));
            let deckle = (smooth(x, y, 5, seed) - 0.5) * 2.4;
            let d = edge + 0.5 + deckle;
            let alpha = (d - 0.5).clamp(0.0, 1.0);
            let tooth = 0.96 + 0.05 * smooth(x, y, 2, seed + 1) + 0.04 * smooth(x, y, 30, seed + 2);
            let (fy, fx) = (f64::from(y) / f64::from(h), f64::from(x) / f64::from(w));
            let mut shade = tooth;
            let mut ink = 0.0f64;
            let weight = 2.2 + 1.4 * smooth(x, y, 40, seed + 3);
            if d > 0.5 && d < 0.5 + weight {
                ink = 0.85;
            }
            match kind {
                Card::Step => {
                    // Standing paper: lit from above, shaded to its foot; folded in pleats.
                    shade *= 1.04 - 0.16 * fy;
                    let pleat = y % 46;
                    if y > 8 && pleat < 2 {
                        shade *= 0.8;
                    } else if y > 8 && pleat < 5 {
                        shade *= 1.06;
                    }
                }
                Card::Bridge => {
                    if y < 6 {
                        shade *= 1.08;
                    } else {
                        shade *= 0.9;
                    }
                    let mid = h / 2 + 2;
                    if (y == mid || y == mid + 1) && x % 14 < 6 && x > 8 && x + 8 < w {
                        ink = ink.max(0.45);
                    }
                }
                Card::Door => {
                    shade *= 1.02 - 0.12 * fy;
                    if (fx - 0.5).abs() * f64::from(w) < 1.0 {
                        shade *= 0.82;
                    }
                }
            }
            let mut rgb = CREAM.map(|c| (c * shade).min(255.0));
            if kind == Card::Door {
                let (dx, dy) = (f64::from(x) + 0.5 - seal.0, f64::from(y) + 0.5 - seal.1);
                let r = engine_core::math::sqrt(dx * dx + dy * dy);
                if r < 20.0 {
                    let warm = 1.0 - 0.25 * (r / 20.0);
                    rgb = GOLD.map(|c| c * warm);
                }
                let angle = engine_core::math::atan2(dy, dx);
                let ray = ((angle * 4.0 / PI).round() - angle * 4.0 / PI).abs() * r;
                if (19.0..23.0).contains(&r) || (r > 7.0 && r < 15.0 && ray < 1.3) {
                    ink = 0.9;
                }
                // A ring of small dots round the seal.
                let dot = (angle * 8.0 / PI).round() * PI / 8.0;
                let (px, py) = (
                    seal.0 + 30.0 * engine_core::math::cos(dot),
                    seal.1 + 30.0 * engine_core::math::sin(dot),
                );
                let (ex, ey) = (f64::from(x) + 0.5 - px, f64::from(y) + 0.5 - py);
                if ex * ex + ey * ey < 4.0 {
                    ink = 0.8;
                }
            }
            for (c, k) in rgb.iter_mut().zip(INK) {
                *c += (k - *c) * ink;
            }
            rgba.extend([
                rgb[0].round() as u8,
                rgb[1].round() as u8,
                rgb[2].round() as u8,
                (alpha * 255.0).round() as u8,
            ]);
        }
    }
    Image::new((w, h), rgba)
}

/// The flare's ring: a soft bright band near its edge over a faint fill, white (tinted by the
/// particle's colour), `RING` pixels across.
pub const RING: u32 = 256;

pub fn ring() -> Result<Image, String> {
    let mut rgba = Vec::with_capacity((RING * RING * 4) as usize);
    let half = f64::from(RING) * 0.5;
    for y in 0..RING {
        for x in 0..RING {
            let (dx, dy) = (f64::from(x) + 0.5 - half, f64::from(y) + 0.5 - half);
            let r = engine_core::math::sqrt(dx * dx + dy * dy) / half;
            let off = (r - 0.84) / 0.07;
            let band = engine_core::math::exp(-off * off);
            let fill = if r < 0.84 { 0.12 * r } else { 0.0 };
            let a = ((band + fill) * 255.0).min(255.0);
            rgba.extend([255, 255, 255, a.round() as u8]);
        }
    }
    Image::new((RING, RING), rgba)
}

/// A one-shot emitter: `count` born at `now`.
fn once(seed: u32, count: u32, life: f64, now: f64) -> Emitter {
    const WINDOW: f64 = 1.0 / 64.0;
    Emitter {
        window: Some(Window {
            start: now,
            duration: WINDOW,
        }),
        ..Emitter::new(seed, f64::from(count) / WINDOW, life)
    }
}

/// The flare's burst at `at` on `layer` at scene time `now`, `radius` its reach: a warm flash, a
/// ring of light swelling out to the reach and fading, sparks streaking out to it, and a few flecks
/// of paper tumbling down. Returns its root (to remove) and the scene time it is over.
pub fn flare(
    scene: &mut Scene,
    at: (f64, f64),
    layer: i32,
    now: f64,
    radius: f64,
    ring: TextureId,
) -> (NodeId, f64) {
    let gone = Color::linear(0.0, 0.0, 0.0, 0.0);
    let seed = (now * 1000.0) as u32;
    let flash = Emitter {
        size: (radius * 1.0, radius * 2.2),
        color: (Color::linear(0.9, 0.62, 0.28, 0.35), gone),
        glow: true,
        ..once(seed, 1, 0.2, now)
    };
    let band = Emitter {
        art: ParticleArt::Sprite {
            texture: ring,
            source: Source {
                x: 0.0,
                y: 0.0,
                width: f64::from(RING),
                height: f64::from(RING),
            },
        },
        size: (radius * 0.6, radius * 2.3),
        color: (
            Color::linear(2.2, 1.6, 0.75, 1.0),
            Color::linear(0.5, 0.25, 0.05, 0.0),
        ),
        glow: true,
        ..once(seed + 1, 1, 0.32, now)
    };
    let sparks = Emitter {
        velocity: (radius * 5.5, 0.0),
        spread: PI,
        speed_spread: 0.3,
        drag: 7.0,
        streak: 0.035,
        size: (9.0, 3.0),
        life_spread: 0.3,
        color: (
            Color::linear(3.0, 1.9, 0.7, 1.0),
            Color::linear(0.6, 0.2, 0.0, 0.0),
        ),
        glow: true,
        ..once(seed + 2, 26, 0.45, now)
    };
    let flecks = Emitter {
        velocity: (radius * 3.0, 0.0),
        spread: PI,
        speed_spread: 0.5,
        drag: 3.0,
        gravity: (0.0, 500.0),
        wobble: (6.0, 3.0),
        size: (8.0, 6.0),
        life_spread: 0.3,
        color: (
            Color::linear(0.95, 0.9, 0.78, 1.0),
            Color::linear(0.0, 0.0, 0.0, 0.0),
        ),
        ..once(seed + 3, 10, 0.9, now)
    };
    burst(scene, at, layer, &[flash, band, sparks, flecks], now + 1.3)
}

/// The lantern's glint as it comes full again: a small soft flash and a few sparks.
pub fn glint(scene: &mut Scene, at: (f64, f64), layer: i32, now: f64) -> (NodeId, f64) {
    let gone = Color::linear(0.0, 0.0, 0.0, 0.0);
    let seed = (now * 1000.0) as u32 ^ 0x9e37;
    let flash = Emitter {
        size: (10.0, 46.0),
        color: (Color::linear(1.4, 1.0, 0.5, 0.6), gone),
        glow: true,
        ..once(seed, 1, 0.22, now)
    };
    let sparks = Emitter {
        velocity: (140.0, 0.0),
        spread: PI,
        speed_spread: 0.4,
        drag: 5.0,
        gravity: (0.0, -60.0),
        size: (5.0, 1.0),
        color: (Color::linear(2.4, 1.5, 0.5, 1.0), gone),
        glow: true,
        ..once(seed + 1, 7, 0.4, now)
    };
    burst(scene, at, layer, &[flash, sparks], now + 0.6)
}

/// A puff of paper as a fold comes fully up, or a seal breaks: cream flecks out from `at`.
pub fn flecks(
    scene: &mut Scene,
    at: (f64, f64),
    layer: i32,
    now: f64,
    count: u32,
) -> (NodeId, f64) {
    let seed = (now * 1000.0) as u32 ^ 0x51ab;
    let flecks = Emitter {
        velocity: (0.0, -220.0),
        spread: PI * 0.6,
        speed_spread: 0.5,
        drag: 2.5,
        gravity: (0.0, 420.0),
        wobble: (5.0, 3.0),
        size: (7.0, 5.0),
        life_spread: 0.3,
        color: (
            Color::linear(0.95, 0.9, 0.78, 1.0),
            Color::linear(0.0, 0.0, 0.0, 0.0),
        ),
        ..once(seed, count, 0.8, now)
    };
    burst(scene, at, layer, &[flecks], now + 1.1)
}

fn burst(
    scene: &mut Scene,
    at: (f64, f64),
    layer: i32,
    emitters: &[Emitter],
    ends: f64,
) -> (NodeId, f64) {
    let root = scene.add(
        Pass::World,
        None,
        layer,
        Visual::Group,
        Transform::at(at.0, at.1),
    );
    for e in emitters {
        scene.add(
            Pass::World,
            Some(root),
            layer,
            Visual::Particles(*e),
            Transform::IDENTITY,
        );
    }
    (root, ends)
}

/// How far up a fold is drawn for how far up it is (0 to 1): springing up past full and settling
/// back, as a pop-up's paper does.
pub fn pop(up: f64) -> f64 {
    let t = up.clamp(0.0, 1.0);
    // An ease-out-back: overshoots by about 8 % near the end.
    const S: f64 = 1.4;
    let u = t - 1.0;
    1.0 + u * u * ((S + 1.0) * u + S)
}
