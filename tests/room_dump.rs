//! Room 1 written out as data, once, from the code that places it (AgenticEngine `DECISIONS.md`,
//! 2026-11-19, "Track E step 5, lanternfold's room 1 as data": the file is dumped once from
//! today's code). With `LANTERNFOLD_DUMP_ROOM` set it writes `data/rooms/room-1.room.toml`;
//! otherwise it checks the committed file is the code written out, and that it reads back exactly
//! (every number, and every anchor).

use engine_rooms::Room;
use lanternfold::lantern::Kind;
use lanternfold::vignette::{self, Ground};

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/rooms/room-1.room.toml");

fn n(v: f64) -> String {
    format!("{v:?}")
}

fn pair((a, b): (f64, f64)) -> String {
    format!("[{}, {}]", n(a), n(b))
}

fn dump() -> String {
    let ground = Ground::new().unwrap();
    let mut out = String::from(
        "# lanternfold's room 1, written out once from the code that placed it (AgenticEngine\n\
         # track E step 5). Edit it as data now; the code that placed it is gone.\n\n[room]\n\
         name = \"lanternfold/room-1\"\nchapter = \"lanternfold\"\n",
    );
    out += &format!("size = {}\n", pair((vignette::WIDTH, 1080.0)));
    for p in vignette::placements() {
        out += "\n[[card]]\n";
        out += &format!("picture = \"{}\"\n", p.picture);
        out += &format!("depth = {}\n", n(p.depth));
        out += &format!("layer = {}\n", p.layer);
        out += &format!("at = {}\n", pair(p.at));
        if p.anchor != (0.0, 0.0) {
            out += &format!("anchor = {}\n", pair(p.anchor));
        }
        if p.depth != 0.0 {
            out += &format!("hinge = {}\n", pair(p.at));
        }
        out += &format!("scale = {}\n", n(p.scale));
        out += &format!("mirror = {}\n", p.mirror);
        let (x, y, w, h) = p.source;
        out += &format!("crop = [{}, {}, {}, {}]\n", n(x), n(y), n(w), n(h));
        if let Some(s) = p.size {
            out += &format!("size = {}\n", pair(s));
        }
        if p.tint != engine_render::color::Color::WHITE {
            let t = p.tint;
            out += &format!(
                "tint = [{}, {}, {}, {}]\n",
                n(t.r as f64),
                n(t.g as f64),
                n(t.b as f64),
                n(t.a as f64)
            );
        }
        out += &format!("folds = {}\n", p.folds);
    }
    let (boxes, points) = vignette::static_solids(&ground);
    for b in boxes {
        out += &format!(
            "\n[[solid]]\nbox = [{}, {}, {}, {}]\n",
            b.aabb.pos.x, b.aabb.pos.y, b.aabb.size.x, b.aabb.size.y
        );
    }
    out += "\n[[ground]]\npoints = [\n";
    for p in points {
        out += &format!("    [{}, {}],\n", p.x, p.y);
    }
    out += "]\n";
    out += &format!(
        "\n[[entity]]\nkind = \"hero/start\"\nat = {}\n",
        pair(vignette::START)
    );
    let beetle_x = ground.top.0 + (ground.top.1 - ground.top.0) * 0.6;
    out += &format!(
        "\n[[entity]]\nkind = \"creature/thorn-beetle\"\nat = {}\nfacing = -1.0\n",
        pair((beetle_x, ground.at(beetle_x)))
    );
    let (folds, doors) = lanternfold::paper::tryout(vignette::FLOOR, vignette::CEILING);
    for f in folds {
        out += &format!(
            "\n[[entity]]\nkind = \"paper/fold\"\nat = {}\nsize = {}\n",
            pair((f.rect.x, f.rect.y)),
            pair((f.rect.w, f.rect.h))
        );
        out += &match f.kind {
            Kind::Step => "fold = \"step\"\n".to_string(),
            Kind::Bridge(side) => format!("fold = \"bridge\"\nhinge_side = {side}\n"),
        };
        out += "tryout = true\n";
    }
    for d in doors {
        out += &format!(
            "\n[[entity]]\nkind = \"paper/door\"\nat = {}\nsize = {}\nseal = {}\ntryout = true\n",
            pair((d.rect.x, d.rect.y)),
            pair((d.rect.w, d.rect.h)),
            pair(d.seal)
        );
    }
    out
}

#[test]
fn room_one_file_is_the_code_written_out_and_reads_back_exactly() {
    let text = dump();
    if std::env::var("LANTERNFOLD_DUMP_ROOM").is_ok() {
        std::fs::create_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/data/rooms")).unwrap();
        std::fs::write(PATH, &text).unwrap();
    }
    let committed = std::fs::read_to_string(PATH).unwrap().replace("\r\n", "\n");
    assert!(
        committed == text,
        "data/rooms/room-1.room.toml isn't the code written out"
    );
    let room = Room::read(&text).unwrap();
    let placed = vignette::placements();
    assert_eq!(room.cards.len(), placed.len());
    for (c, p) in room.cards.iter().zip(&placed) {
        assert_eq!(c.picture.as_str(), p.picture);
        assert_eq!(c.crop, Some(p.source), "{}", p.picture);
        assert_eq!(
            (c.layer, c.scale, c.mirror, c.folds),
            (Some(p.layer), p.scale, p.mirror, p.folds)
        );
        assert_eq!((c.size, c.depth), (p.size, p.depth));
        assert_eq!(c.at, p.at, "{}", p.picture);
        assert_eq!(c.anchor.unwrap_or((0.0, 0.0)), p.anchor, "{}", p.picture);
        if let Some([r, g, b, a]) = c.tint {
            assert_eq!(
                (r as f32, g as f32, b as f32, a as f32),
                (p.tint.r, p.tint.g, p.tint.b, p.tint.a)
            );
        }
    }
}
