//! The bar test's cut-out rigs: engine-cutout's rigs (`engine/cutout`; `DECISIONS.md`, 2026-11-16,
//! "Track G: the cut-out rig code moves into the engine"), read from the bar test's art, and the
//! bar test's own look on top of them, the paper puppet's rims and shadows (`DECISIONS.md`,
//! 2026-11-15, "a pop-up book look").

pub use engine_cutout::{Part, PartArt, Rig, RigFile, picture, track};
use engine_render::color::Color;
use engine_render::named::NamedAtlas;
use engine_render::rig::Skin;
use engine_render::scene::Visual;

/// The art for part `$id` of rig file `$rig` (`art/rigs/$rig.rig.toml`), embedded: the picture
/// named (under `art/`), the cutter's mask and the part's log.
macro_rules! part_art {
    ($rig:literal, $id:literal, $picture:literal) => {
        $crate::cutout::PartArt::new(
            $id,
            &include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/art/", $picture))[..],
            &include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/art/rigs/",
                $rig,
                "-",
                $id,
                ".mask.png"
            ))[..],
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/art/masters/character/",
                $rig,
                "-",
                $id,
                ".prov.toml"
            )),
        )
    };
}
pub(crate) use part_art;

/// Rig file `art/rigs/$rig.rig.toml`, embedded.
macro_rules! rig_file {
    ($rig:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/art/rigs/",
            $rig,
            ".rig.toml"
        ))
    };
}
pub(crate) use rig_file;

/// The paper puppet's look on a rig.
pub trait PaperRig {
    /// Adds the parts' pictures to `atlas` with what makes the rig a paper puppet (`DECISIONS.md`,
    /// 2026-11-15, "a pop-up book look"): each part's silhouette grown by `rim_px` pixels
    /// ([`rim`]), named `<part>-rim`, and its shadow ([`shadow`]), `<part>-shadow`. Drawn
    /// as copies of the rig behind it, the rims show only round the whole figure, as if it were
    /// cut in one piece.
    fn add_paper_to(&self, atlas: &mut NamedAtlas, rim_px: u32) -> Result<(), String>;

    /// The parts' rims, as [`Rig::skin`] places their pictures, tinted `tint`: for a copy of the
    /// rig drawn just behind it.
    fn rim_skin(&self, tint: Color) -> Skin;

    /// The parts' shadows, as [`Rig::skin`] places their pictures, tinted `tint`: for a copy of
    /// the rig drawn behind its rim.
    fn shadow_skin(&self, tint: Color) -> Skin;
}

impl PaperRig for Rig {
    fn add_paper_to(&self, atlas: &mut NamedAtlas, rim_px: u32) -> Result<(), String> {
        let origin = format!("rig {}", self.name);
        for (name, part) in self.texture_names().iter().zip(&self.parts) {
            let image = picture(part)?;
            let grown = rim(&image, rim_px)?;
            let add = |atlas: &mut NamedAtlas, name: &str, image| {
                atlas.add(name, &origin, image).map_err(|e| e.to_string())
            };
            add(atlas, &format!("{name}-shadow"), shadow(&grown)?)?;
            add(atlas, &format!("{name}-rim"), grown)?;
            add(atlas, name, image)?;
        }
        Ok(())
    }

    fn rim_skin(&self, tint: Color) -> Skin {
        copy_skin(self, "rim", "-rim", 1.0, tint)
    }

    fn shadow_skin(&self, tint: Color) -> Skin {
        copy_skin(self, "shadow", "-shadow", 0.5, tint)
    }
}

/// [`Rig::skin`] with each texture swapped for the one named from it with `suffix`, read at
/// `resolution` of the part's size.
fn copy_skin(rig: &Rig, what: &str, suffix: &str, resolution: f64, tint: Color) -> Skin {
    let mut skin = rig.skin();
    for entry in &mut skin.entries {
        if let Visual::Sprite(sprite) = &mut entry.visual {
            sprite.texture = crate::textures::derived(sprite.texture, suffix);
            sprite.source.width *= resolution;
            sprite.source.height *= resolution;
            sprite.tint = tint;
        }
    }
    skin.name = format!("{} {what}", rig.name);
    skin
}

/// The paper art, made at load by the engine (AgenticEngine track F step 2): moved from here
/// unchanged.
pub use engine_popup::art::{paper, rim, shadow};
