//! Room 1 from its data file (AgenticEngine track E step 5; its `DECISIONS.md`, 2026-11-19,
//! "Track E step 5, lanternfold's room 1 as data" and "Track E step 5, a card's anchor"):
//! `data/rooms/room-1.room.toml`, read through engine-rooms. Its cards become the backdrop's
//! placements (lanternfold builds its own pop-up cards from them); its solids and ground line the
//! physics' fixed solids; its entities, through a spawner per kind, the hero's start, the beetle's
//! and the try-out pieces.
//!
//! The ground the creatures walk on stays traced from the mound's picture (`Ground`), a game rule;
//! the physics' ground line in the file is that ground rounded every 8 units.

use std::sync::LazyLock;

use engine_agent::doc::{Entry, Item};
use engine_core::vec::IVec2;
use engine_physics::{Aabb, SolidBox};
use engine_render::color::Color;
use engine_rooms::{Entity, Room, Spawners};

use crate::lantern::{Door, Fold, Kind, Rect};
use crate::vignette::Placement;

/// Room 1, as read.
pub static ROOM: LazyLock<Room> = LazyLock::new(|| {
    Room::read(crate::data::text("room/room-1"))
        .unwrap_or_else(|e| panic!("data/rooms/room-1.room.toml: {e}"))
});

/// What room 1's entities give the game.
#[derive(Clone, Debug, Default)]
pub struct Spawned {
    pub start: Option<(f64, f64)>,
    pub beetle: Option<(f64, f64)>,
    pub folds: Vec<Fold>,
    pub doors: Vec<Door>,
}

fn number(e: &Entry, what: &str) -> Result<f64, String> {
    match e.item {
        Item::Int(v) => Ok(v as f64),
        Item::Float(v) => Ok(v),
        _ => Err(format!("{what} must be a number")),
    }
}

fn pair(entity: &Entity, key: &str) -> Result<(f64, f64), String> {
    let e = entity
        .props
        .get(key)
        .ok_or_else(|| format!("needs `{key}`"))?;
    match &e.item {
        Item::Array(a) if a.items.len() == 2 => {
            Ok((number(&a.items[0], key)?, number(&a.items[1], key)?))
        }
        _ => Err(format!("{key} must be two numbers")),
    }
}

fn rect(e: &Entity) -> Result<Rect, String> {
    let (w, h) = pair(e, "size")?;
    Ok(Rect::new(e.at.0, e.at.1, w, h))
}

/// The spawners for room 1's kinds.
fn spawners() -> Spawners<Spawned> {
    let mut s: Spawners<Spawned> = Spawners::new();
    s.add("hero/start", |out: &mut Spawned, e: &Entity, _| {
        out.start = Some(e.at);
        Ok(())
    });
    s.add(
        "creature/thorn-beetle",
        |out: &mut Spawned, e: &Entity, _| {
            out.beetle = Some(e.at);
            Ok(())
        },
    );
    s.add("paper/fold", |out: &mut Spawned, e: &Entity, _| {
        let kind = match e.props.get("fold").map(|f| &f.item) {
            Some(Item::Str(k)) if k == "step" => Kind::Step,
            Some(Item::Str(k)) if k == "bridge" => {
                let side = match e.props.get("hinge_side").map(|s| &s.item) {
                    Some(Item::Int(v)) => *v as i8,
                    _ => return Err("a bridge needs `hinge_side`, 1 or -1".into()),
                };
                Kind::Bridge(side)
            }
            _ => return Err("`fold` must be \"step\" or \"bridge\"".into()),
        };
        out.folds.push(Fold::new(rect(e)?, kind));
        Ok(())
    });
    s.add("paper/door", |out: &mut Spawned, e: &Entity, _| {
        out.doors.push(Door::new(rect(e)?, pair(e, "seal")?));
        Ok(())
    });
    s
}

/// Room 1's entities, spawned.
pub static SPAWNED: LazyLock<Spawned> = LazyLock::new(|| {
    let mut out = Spawned::default();
    spawners()
        .spawn(&ROOM, &mut out, (0.0, 0.0))
        .unwrap_or_else(|e| panic!("data/rooms/room-1.room.toml: {e}"));
    out
});

/// Where the wanderer starts: its box's top-left.
pub fn start() -> (f64, f64) {
    SPAWNED.start.expect("room 1 has a hero/start")
}

/// Where the beetle starts patrolling.
pub fn beetle_x() -> f64 {
    SPAWNED.beetle.expect("room 1 has a beetle").0
}

/// The try-out's folds and doors.
pub fn tryout() -> (Vec<Fold>, Vec<Door>) {
    (SPAWNED.folds.clone(), SPAWNED.doors.clone())
}

/// The backdrop's placements, from the room's cards.
pub fn placements() -> Vec<Placement> {
    ROOM.cards
        .iter()
        .map(|c| Placement {
            picture: c.picture.as_str().to_string(),
            source: c.crop.expect("room 1's cards give their crop"),
            anchor: c.anchor.unwrap_or((0.0, 0.0)),
            tint: c.tint.map_or(Color::WHITE, |[r, g, b, a]| {
                Color::linear(r as f32, g as f32, b as f32, a as f32)
            }),
            layer: c.layer.expect("room 1's cards give their layer"),
            at: c.at,
            scale: c.scale,
            mirror: c.mirror,
            size: c.size,
            depth: c.depth,
            folds: c.folds,
        })
        .collect()
}

/// The room's fixed solids and its ground line's points, for the physics.
pub fn static_solids() -> (Vec<SolidBox>, Vec<IVec2>) {
    let boxes = ROOM
        .solids
        .iter()
        .map(|s| SolidBox {
            aabb: Aabb::new(
                IVec2::new(s.rect.0, s.rect.1),
                IVec2::new(s.rect.2, s.rect.3),
            ),
            layer: s.layer,
            height: None,
        })
        .collect();
    let points = ROOM.grounds[0]
        .points
        .iter()
        .map(|&(x, y)| IVec2::new(x, y))
        .collect();
    (boxes, points)
}
