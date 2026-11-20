//! Room 1's picture, as a pixel golden (AgenticEngine `DECISIONS.md`, 2026-11-19, "Track E step 5,
//! lanternfold's room 1 as data"): the vignette at step 60 with no input, drawn on WARP as the
//! shots tool draws its stills (each step drawn, so what the GPU simulates has run), its bytes
//! hashed. Recorded before room 1 moved to data, so the move must keep the picture byte for byte.

#![cfg(not(target_arch = "wasm32"))]

use engine_core::state_hash::StateHasher;
use engine_platform::input::ActionMap;
use engine_render::gpu::{Target, read_rgba};
use engine_render::renderer::Renderer;
use engine_testkit::pixels::{Rasterizer, block_on, gpu};
use lanternfold::vignette::{self, Action, VIEW};
use lanternfold::world::Play;

/// Recorded on WARP on 2026-11-19, before the move to data, which kept it byte for byte; recorded
/// again the same day at the engine's track L step 4, when the double jump's page's card joined the
/// atlas and repacked it: one pixel of 2,073,600 moved by one level.
const ROOM_ONE: u64 = 0xc9d6d8cb587def8a;

#[test]
fn room_one_draws_as_recorded() {
    let gpu = gpu(Rasterizer::Warp).unwrap();
    let mut renderer = Renderer::with_samples(&gpu, 1).unwrap();
    renderer.set_hdr(&gpu, true).unwrap();
    vignette::load(&gpu, &mut renderer).unwrap();
    let mut map: ActionMap<Action> = ActionMap::new();
    vignette::bind(&mut map);
    let mut game = Play::default();
    let size = (VIEW.0 as u32, VIEW.1 as u32);
    let target = Target::new(&gpu, size);
    for _ in 0..=60 {
        game.step(&map.take_step());
        let frame = game.scene().frame(1.0, VIEW);
        renderer.render(&gpu, &frame, VIEW, &target, vignette::sky());
    }
    let rgba = block_on(read_rgba(&gpu, &target)).unwrap();
    let mut hasher = StateHasher::new();
    hasher.write_bytes(&rgba);
    let hash = hasher.finish();
    assert_eq!(hash, ROOM_ONE, "{hash:#018x}");
}
