//! The map and its teaching check (`src/map.rs`; `DECISIONS.md`, Nov 16).

use lanternfold::map::{self, read};

#[test]
fn the_area_holds_to_the_teaching_rule() {
    let map = map::map();
    assert_eq!(map.rooms.len(), 14);
    assert_eq!(map.pages.len(), 6);
    assert_eq!(map.check(), Vec::<String>::new());
}

#[test]
fn the_walk_learns_the_moves_in_the_decided_order() {
    let map = map::map();
    let learned: Vec<u32> = map
        .walk()
        .waves
        .iter()
        .map(|w| w.learned)
        .filter(|&l| l != 0)
        .collect();
    let order: Vec<u32> = (0..map.moves.len()).map(|m| 1 << m).collect();
    assert_eq!(learned, order);
    assert_eq!(
        map.moves,
        [
            "flare",
            "paper",
            "double-jump",
            "wall-jump",
            "dash",
            "glide"
        ]
    );
}

/// A two-move map: `a` taught in room one, `b` in room two, the finale in room three.
fn tiny(ways: &str, pages: &str) -> String {
    format!(
        r#"moves = ["a", "b"]
start = "one"

[[room]]
id = "one"
number = 1
name = "One"
chapter = "c"
teaches = "a"

[[room]]
id = "two"
number = 2
name = "Two"
chapter = "c"
teaches = "b"

[[room]]
id = "three"
number = 3
name = "Three"
chapter = "c"
finale = true
{ways}{pages}"#
    )
}

const GOOD_WAYS: &str = r#"
[[way]]
between = ["one", "two"]
needs = ["a"]

[[way]]
between = ["two", "three"]
needs = ["b"]
"#;

#[test]
fn a_map_that_teaches_in_order_passes() {
    assert_eq!(
        read(&tiny(GOOD_WAYS, "")).unwrap().check(),
        Vec::<String>::new()
    );
}

#[test]
fn two_moves_learned_at_once_are_reported() {
    // Room two is open from the start, so both moves come in the first wave.
    let ways = r#"
[[way]]
between = ["one", "two"]
needs = []

[[way]]
between = ["two", "three"]
needs = ["a", "b"]
"#;
    let problems = read(&tiny(ways, "")).unwrap().check();
    assert!(
        problems.iter().any(|p| p.contains("learns a, b together")),
        "{problems:?}"
    );
}

#[test]
fn a_move_needed_before_it_is_taught_leaves_rooms_unreached() {
    // The way to room two needs b, which only room two teaches.
    let ways = r#"
[[way]]
between = ["one", "two"]
needs = ["b"]

[[way]]
between = ["two", "three"]
needs = []
"#;
    let problems = read(&tiny(ways, "")).unwrap().check();
    assert!(
        problems.iter().any(|p| p.contains("never reaches Two")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.contains("never learns b")),
        "{problems:?}"
    );
}

#[test]
fn a_page_open_on_the_first_visit_is_reported() {
    let page = r#"
[[page]]
room = "two"
place = "a shelf"
needs = ["a"]
"#;
    let problems = read(&tiny(GOOD_WAYS, page)).unwrap().check();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("can be reached on the first visit")),
        "{problems:?}"
    );
}

#[test]
fn a_fall_that_strands_the_wanderer_is_reported() {
    // From room one a fall leads to room three's side of a way that needs b, never taught there.
    let text = r#"moves = ["a", "b"]
start = "one"

[[room]]
id = "one"
number = 1
name = "One"
chapter = "c"
teaches = "a"

[[room]]
id = "pit"
number = 2
name = "Pit"
chapter = "c"

[[room]]
id = "two"
number = 3
name = "Two"
chapter = "c"
teaches = "b"

[[room]]
id = "end"
number = 4
name = "End"
chapter = "c"
finale = true

[[way]]
between = ["one", "pit"]
needs = []
one_way = true

[[way]]
between = ["one", "two"]
needs = ["a"]

[[way]]
between = ["two", "end"]
needs = ["b"]

[[way]]
between = ["pit", "end"]
needs = ["b"]
"#;
    let problems = read(text).unwrap().check();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("from Pit") && p.contains("can't be reached")),
        "{problems:?}"
    );
}

#[test]
fn a_move_no_way_needs_is_reported() {
    let ways = r#"
[[way]]
between = ["one", "two"]
needs = ["a"]

[[way]]
between = ["two", "three"]
needs = ["a"]
"#;
    let problems = read(&tiny(ways, "")).unwrap().check();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("no way or page needs b")),
        "{problems:?}"
    );
}

// ---- AgenticEngine track D step 3 (its `DECISIONS.md`, 2026-11-30, "Track D step 3,
// lanternfold's room 1 and map"): a built room's file, and the ways between built rooms. ----

#[test]
fn a_built_room_gives_its_file_and_ways_between_built_rooms_are_found() {
    // A page, since the map reader requires one.
    let page = "
[[page]]
room = \"two\"
place = \"a shelf\"
needs = [\"a\"]
";
    let text = tiny(GOOD_WAYS, page)
        .replace(
            "teaches = \"a\"",
            "teaches = \"a\"\nfile = \"data/rooms/one.room.toml\"",
        )
        .replace(
            "teaches = \"b\"",
            "teaches = \"b\"\nfile = \"data/rooms/two.room.toml\"",
        );
    let m = read(&text).unwrap();
    assert_eq!(m.rooms[0].file.as_deref(), Some("data/rooms/one.room.toml"));
    assert_eq!(m.rooms[2].file, None);
    // One to two: both built. Two to three: three isn't.
    assert_eq!(m.built_ways(), [0]);
    // Until how such a way is crossed is decided, it is reported, not passed over.
    let found = m.check_built();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("One") && found[0].contains("Two"),
        "{found:?}"
    );
    // A file that isn't a string is refused.
    assert!(read(&text.replace("\"data/rooms/one.room.toml\"", "1")).is_err());
}

#[test]
fn todays_map_has_no_ways_between_built_rooms() {
    let m = map::map();
    assert!(m.built_ways().is_empty());
    assert_eq!(m.check_built(), Vec::<String>::new());
}
