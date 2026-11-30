//! `cargo run --release --features play --bin play -- <script> [out folder]`: a play script run over
//! lanternfold, headless, by the engine's play tool (AgenticEngine track D+Q step 5d; its
//! `DECISIONS.md`, 2026-11-30, "Track D+Q step 5, the play tool" and "Track D+Q step 5c, the play
//! tool's debug view"). Frames are drawn on WARP at the view's size (with the debug overlay when the
//! script says `debug = true`) and written, with a contact sheet and the log, to the out folder
//! (`target/play/<script's name>` if not given); the log and where the wanderer ended are printed.
//!
//! The script's room must be room 1 (or left out), and its powers none or every one (the try-out):
//! the game has no other way to set them yet (mine).

use std::path::PathBuf;
use std::process::ExitCode;

use engine_play::{Script, draw, run, write};
use engine_render::image::Image;
use engine_render::renderer::Renderer;
use engine_testkit::pixels::{Rasterizer, block_on, gpu};
use lanternfold::play::PlayGame;
use lanternfold::vignette::{self, VIEW};

const EVERY: [&str; 6] = [
    "flare",
    "paper",
    "double-jump",
    "wall-jump",
    "dash",
    "glide",
];

fn go() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("usage: play <script> [out folder]")?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let script = Script::read(&text).map_err(|e| format!("{path}: {e}"))?;
    if script.room.as_deref().is_some_and(|r| r != "room-1") {
        return Err(format!("{path}: lanternfold has only room-1 to play"));
    }
    let mut powers = script.powers.clone();
    powers.sort();
    let mut every = EVERY.map(String::from).to_vec();
    every.sort();
    let tryout = match powers.len() {
        0 => false,
        _ if powers == every => true,
        _ => {
            return Err(format!(
                "{path}: lanternfold's play binary can give no powers or every one ({})",
                EVERY.join(", ")
            ));
        }
    };
    let name = std::path::Path::new(&path)
        .file_stem()
        .map_or("play".into(), |s| {
            s.to_string_lossy().trim_end_matches(".play").to_string()
        });
    let out = args
        .next()
        .map_or_else(|| PathBuf::from("target/play").join(&name), PathBuf::from);

    let gpu = gpu(Rasterizer::Warp)?;
    let mut renderer = Renderer::with_samples(&gpu, 1)?;
    renderer.set_hdr(&gpu, true)?;
    vignette::load(&gpu, &mut renderer)?;
    let size = (VIEW.0 as u32, VIEW.1 as u32);
    let mut game = PlayGame::new(tryout);
    let mut frames: Vec<(u32, Image)> = Vec::new();
    let log = run(&script, &mut game, |game: &PlayGame, step, _| {
        let debug = script.debug.then(|| game.debug_shapes());
        let rgba = block_on(draw(
            &gpu,
            &mut renderer,
            game.play().scene(),
            size,
            vignette::sky(),
            debug,
        ))?;
        frames.push((step, Image::new(size, rgba)?));
        Ok(())
    })?;
    let written = write(&out, &name, &frames, &log)?;
    for line in &log {
        println!("{line}");
    }
    let (x, y) = game.play().hero().pos;
    println!("end: the wanderer at ({x:.0}, {y:.0})");
    for p in written {
        println!("wrote {}", p.display());
    }
    Ok(())
}

fn main() -> ExitCode {
    match go() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("play: {e}");
            ExitCode::FAILURE
        }
    }
}
