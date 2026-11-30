//! lanternfold's textures by name (AgenticEngine track P step 4; its `DECISIONS.md`, 2026-11-18,
//! "Track P step 4, lanternfold on names"): no hand-numbered ids. Only `src/textures.rs` makes a
//! `TextureId`, from the registry; every rig picture has its rim and shadow; the names number from
//! the base in sorted order.

use lanternfold::textures::{BASE, REGISTRY, derived, name_of, names, tex};

#[test]
fn only_the_registry_makes_a_texture_id() {
    // Every file under src, its folders too (src/agent/ since 64b68ed).
    let mut dirs = vec![std::path::PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src"
    ))];
    let mut files = Vec::new();
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                files.push(path);
            }
        }
    }
    assert!(
        files.iter().any(|p| p.ends_with("agent/window.rs")),
        "it looks in folders"
    );
    for path in files {
        if path.file_name().unwrap() == "textures.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(
            !text.contains("TextureId("),
            "{} makes a TextureId by number",
            path.display()
        );
    }
}

#[test]
fn the_names_number_from_the_base_and_derived_textures_exist() {
    assert_eq!(REGISTRY.len(), names().len(), "no name twice");
    let first = REGISTRY.iter().next().unwrap().0.id();
    assert_eq!(first, BASE);
    for (handle, name) in REGISTRY.iter() {
        assert_eq!(
            name_of(engine_render::scene::TextureId(handle.id())),
            name.as_str()
        );
    }
    let torso = tex("figure/torso");
    assert_eq!(name_of(derived(torso, "-rim")), "figure/torso-rim");
    assert_eq!(name_of(derived(torso, "-shadow")), "figure/torso-shadow");
    assert_eq!(name_of(tex("book/white")), "book/white");
}
