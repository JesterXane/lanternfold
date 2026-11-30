//! `cargo run --release --features agent,play --bin agent-stills -- [out folder]`: the agent in the
//! game, drawn for AgenticEngine track D+Q's demo (its `DECISIONS.md`, 2026-11-30, "Track D+Q step
//! 6c, lanternfold's approvals" and "Track D+Q's demo, native only"). The try-out runs with the
//! agent's service as the window has it (no MCP server: requests go through its handle, as a
//! transport's do), and four stills are drawn on this machine's GPU and on WARP:
//!
//! - **d1-start:** the try-out after a second, no request;
//! - **d2-card:** `player.teleport` waiting, its card over the play;
//! - **d3-teleported:** approved with A (allow the session), 40 steps on;
//! - **d4-debug:** `debug.view` on, allowed without a card now, the solids and the wanderer's box.
//!
//! Each is written to the out folder (`target/demo/dq` if not given) as `<device>-<still>.png`.

use std::path::PathBuf;
use std::process::ExitCode;

use engine_platform::input::ActionMap;
use engine_render::gpu::{Gpu, Target, read_rgba};
use engine_render::image::Image;
use engine_render::renderer::Renderer;
use engine_render::wgpu;
use engine_testkit::pixels::{Rasterizer, block_on, gpu};
use lanternfold::agent::Agent;
use lanternfold::vignette::{self, Action, VIEW};
use lanternfold::world::Play;

/// This machine's GPU, as `lanternfold-shots` asks for it.
fn machine() -> Result<Gpu, String> {
    let mut last = String::from("no backends to try");
    for backends in engine_host::hdr_output::native_backends(cfg!(windows)) {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }));
        match adapter {
            Ok(adapter) => return block_on(Gpu::new(adapter)),
            Err(e) => last = format!("no GPU adapter on {backends:?}: {e}"),
        }
    }
    Err(last)
}

struct Still<'a> {
    gpu: &'a Gpu,
    renderer: Renderer,
}

impl Still<'_> {
    /// The play's scene now, with the debug overlay when `debug`; the card's shapes loaded first.
    fn draw(&mut self, play: &Play, agent: &mut Agent, debug: bool) -> Result<Image, String> {
        for (id, shape) in agent.take_shapes() {
            self.renderer.remove_shape(id);
            self.renderer.add_shape(self.gpu, id, shape)?;
        }
        let mut frame = play.scene().frame(1.0, VIEW);
        if !debug {
            frame.debug.clear();
        }
        self.renderer.set_debug_shown(debug);
        let size = (VIEW.0 as u32, VIEW.1 as u32);
        let target = Target::new(self.gpu, size);
        self.renderer
            .render(self.gpu, &frame, VIEW, &target, vignette::sky());
        Image::new(size, block_on(read_rgba(self.gpu, &target))?)
    }
}

fn steps(play: &mut Play, agent: &mut Agent, map: &mut ActionMap<Action>, n: u32) {
    for _ in 0..n {
        play.step(&map.take_step());
        agent.after_step(play);
    }
}

fn stills(gpu: &Gpu) -> Result<Vec<(&'static str, Image)>, String> {
    let mut renderer = Renderer::with_samples(gpu, 1)?;
    renderer.set_hdr(gpu, true)?;
    vignette::load(gpu, &mut renderer)?;
    let mut still = Still { gpu, renderer };
    let mut map = ActionMap::new();
    vignette::bind(&mut map);
    let mut play = Play::new(true);
    let mut agent = Agent::new(&mut play, false);
    let mut out = Vec::new();

    steps(&mut play, &mut agent, &mut map, 60);
    out.push(("d1-start", still.draw(&play, &mut agent, false)?));

    let handle = agent.handle();
    let session = handle
        .open_session(&agent.token(), "claude")
        .map_err(|e| format!("no session: {e:?}"))?;
    let hero = play.hero();
    let to = (hero.pos.0 + 28.0 + 300.0, hero.pos.1 + 120.0 - 250.0);
    let teleport = handle.send_as(
        session,
        "player.teleport",
        &format!(r#"{{"x": {}, "y": {}}}"#, to.0, to.1),
    );
    steps(&mut play, &mut agent, &mut map, 1);
    out.push(("d2-card", still.draw(&play, &mut agent, false)?));

    agent.key(engine_platform::input::Key::KeyA);
    steps(&mut play, &mut agent, &mut map, 40);
    match teleport.try_take() {
        Some(Ok(_)) => {}
        other => return Err(format!("the teleport wasn't answered with ok: {other:?}")),
    }
    out.push(("d3-teleported", still.draw(&play, &mut agent, false)?));

    let view = handle.send_as(session, "debug.view", r#"{"on": true}"#);
    steps(&mut play, &mut agent, &mut map, 1);
    match view.try_take() {
        Some(Ok(_)) if play.debug_view() => {}
        other => return Err(format!("debug.view wasn't answered with ok: {other:?}")),
    }
    out.push(("d4-debug", still.draw(&play, &mut agent, true)?));
    Ok(out)
}

fn go() -> Result<(), String> {
    let out = std::env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("target/demo/dq"), PathBuf::from);
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    for (device, gpu) in [("gpu", machine()?), ("warp", gpu(Rasterizer::Warp)?)] {
        let info = gpu.adapter.get_info();
        println!("{device}: {} ({:?})", info.name, info.backend);
        for (name, image) in stills(&gpu)? {
            let path = out.join(format!("{device}-{name}.png"));
            std::fs::write(&path, image.encode_png()?)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            println!("wrote {}", path.display());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match go() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("agent-stills: {e}");
            ExitCode::FAILURE
        }
    }
}
