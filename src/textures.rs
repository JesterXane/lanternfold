//! lanternfold's textures by name (AgenticEngine track P step 4; its `DECISIONS.md`, 2026-11-18,
//! "Track P step 4, lanternfold on names" and "Track P step 4, rigs and derived textures by
//! name"): no hand-numbered ids. Every texture has a `kind/name`:
//! - the paper rigs' pictures are `<rig>/<part>`, each with its rim `<rig>/<part>-rim` and its
//!   shadow `<rig>/<part>-shadow`;
//! - the backdrop's pieces are named for their art (`backdrop/bt-ink-sky-1`), a papered piece's
//!   shadow `<name>-shadow`;
//! - the book's and the try-out's are `book/...`, `effect/ring` and `card/fold-<i>`,
//!   `card/door-<i>`.
//!
//! [`REGISTRY`] numbers them from [`BASE`] in sorted name order; the vignette's atlas is loaded
//! through the engine's `NamedAtlas` with the same names, and checked to agree.

use std::collections::HashMap;
use std::sync::LazyLock;

use engine_assets::{Registry, RegistryBuilder, Texture};
use engine_render::scene::TextureId;

/// The first id the names take: clear of ids the engine numbers itself.
pub const BASE: u32 = 1_000;

/// Every texture's name: the paper rigs' pictures with their rims and shadows, then the
/// vignette's own.
pub fn names() -> Vec<String> {
    let mut out = Vec::new();
    for rig in [
        crate::figure::rig_unnamed(),
        crate::thorn_beetle::rig_unnamed(),
    ] {
        for n in rig.texture_names() {
            out.push(format!("{n}-rim"));
            out.push(format!("{n}-shadow"));
            out.push(n);
        }
    }
    out.extend(crate::vignette::texture_names());
    out
}

/// The textures by name, numbered from [`BASE`].
pub static REGISTRY: LazyLock<Registry<Texture>> = LazyLock::new(|| {
    let mut b = RegistryBuilder::new();
    for n in names() {
        b.add(&n, "lanternfold's textures")
            .unwrap_or_else(|e| panic!("lanternfold's textures: {e}"));
    }
    b.finish_at(BASE)
});

/// Each id's name.
static BY_ID: LazyLock<HashMap<u32, String>> = LazyLock::new(|| {
    REGISTRY
        .iter()
        .map(|(h, n)| (h.id(), n.as_str().to_string()))
        .collect()
});

/// The texture named `name`. Panics, naming the near names, if there is none: the names are fixed
/// in code, so a missing one is a bug.
pub fn tex(name: &str) -> TextureId {
    TextureId(
        REGISTRY
            .get(name)
            .unwrap_or_else(|e| panic!("lanternfold's textures: {e}"))
            .id(),
    )
}

/// The texture made from `id`'s: its name with `suffix` (`-rim`, `-shadow`).
pub fn derived(id: TextureId, suffix: &str) -> TextureId {
    tex(&format!("{}{suffix}", name_of(id)))
}

/// `id`'s name. Panics if it has none.
pub fn name_of(id: TextureId) -> &'static str {
    BY_ID
        .get(&id.0)
        .unwrap_or_else(|| panic!("texture {} has no name", id.0))
}
