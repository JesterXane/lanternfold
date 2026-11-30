//! lanternfold's data files by name (AgenticEngine track P step 4; its `DECISIONS.md`, 2026-11-18,
//! "Track P step 4, lanternfold on names"): the movement's and the lantern's tunings, the map, and
//! the combat files, built in and read through the engine's `DataFiles`.

use std::sync::LazyLock;

use engine_assets::DataFiles;

/// The data files, by name.
pub static DATA: LazyLock<DataFiles> = LazyLock::new(|| {
    let mut files = DataFiles::builder();
    for (name, origin, text) in [
        (
            "tuning/movement",
            "data/movement.toml",
            include_str!("../data/movement.toml"),
        ),
        (
            "tuning/lantern",
            "data/lantern.toml",
            include_str!("../data/lantern.toml"),
        ),
        (
            "map/vignette",
            "data/map.toml",
            include_str!("../data/map.toml"),
        ),
        (
            "room/room-1",
            "data/rooms/room-1.room.toml",
            include_str!("../data/rooms/room-1.room.toml"),
        ),
        (
            "page/double-jump",
            "data/pages/double-jump.page.toml",
            include_str!("../data/pages/double-jump.page.toml"),
        ),
        (
            "play/first-step",
            "data/play/first-step.play.toml",
            include_str!("../data/play/first-step.play.toml"),
        ),
        (
            "combat/beetle",
            "data/beetle.combat.toml",
            include_str!("../data/beetle.combat.toml"),
        ),
        (
            "combat/wanderer",
            "data/wanderer.combat.toml",
            include_str!("../data/wanderer.combat.toml"),
        ),
    ] {
        files
            .add(name, origin, text)
            .unwrap_or_else(|e| panic!("lanternfold's data files: {e}"));
    }
    files.finish()
});

/// The text of the data file named `name`. Panics, naming the near names, if there is none.
pub fn text(name: &str) -> &'static str {
    DATA.get(name)
        .unwrap_or_else(|e| panic!("lanternfold's data files: {e}"))
}
