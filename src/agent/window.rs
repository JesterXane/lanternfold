//! The agent in the window (native only): its service and MCP server, served each step, the debug
//! shapes, and the approval card while a write waits.

use engine_ecs_agent::{AgentConfig, Handle, McpConfig, McpServer, Service, register_reads};
use engine_glue::agent::{DebugView, register_game_tools};
use engine_platform::input::Key;
use engine_render::color::Color;
use engine_render::letters::{Lettering, cut_line};
use engine_render::scene::{MeshId, NodeId, Pass, Visual};
use engine_render::shapes::{Paint, Part, Path, Shape, Stroke};
use engine_render::transform::Transform;

use super::{card_text, tools};
use crate::vignette::Stage;
use crate::world::Play;

/// The card's meshes: its paper, its first line and its second.
pub const CARD_MESHES: [MeshId; 3] = [MeshId(8_100), MeshId(8_101), MeshId(8_102)];
/// The card's margin from the screen's top right corner (1920 by 1080), and its layer, over the play
/// (mine: top right, clear of the tutorial page at the top middle and the lanterns at the top left).
const CARD_MARGIN: f64 = 40.0;
const SCREEN_W: f64 = 1920.0;
const CARD_LAYER: i32 = 2_000;

/// The agent in the window: its service (and MCP server), the card while a write waits, and the
/// card's shapes waiting to be loaded.
pub struct Agent {
    service: Service,
    server: Option<McpServer>,
    clock: engine_host::HostClock,
    /// The approval the card shows.
    shown: Option<u64>,
    nodes: Vec<NodeId>,
    shapes: Vec<(MeshId, Shape)>,
    /// The card's box on the screen while it shows: left, top, right, bottom.
    card: Option<(f64, f64, f64, f64)>,
}

/// The card's three shapes for its two lines, each centred on (0, 0) (mine: pale paper, an inked
/// edge, the lines in the engine's cut-paper capitals).
fn card_shapes(lines: &(String, String)) -> (Vec<(MeshId, Shape)>, (f64, f64)) {
    let ink = Color::srgb8(40, 32, 28, 255);
    let first = cut_line(&lines.0, 34.0, &Lettering::DEFAULT);
    let second = cut_line(&lines.1, 24.0, &Lettering::DEFAULT);
    let (w, h) = (first.width.max(second.width) + 80.0, 130.0);
    let path = || {
        Path::rounded_rect(
            (-w / 2.0) as f32,
            (-h / 2.0) as f32,
            w as f32,
            h as f32,
            14.0,
        )
    };
    let paper = Shape {
        parts: vec![
            Part::fill(path(), Paint::Solid(Color::srgb8(240, 230, 208, 245))),
            Part::stroke(path(), Stroke::new(3.0), Paint::Solid(ink)),
        ],
        pen: None,
    };
    (
        vec![
            (CARD_MESHES[0], paper),
            (CARD_MESHES[1], first.to_shape(ink, None)),
            (CARD_MESHES[2], second.to_shape(ink, None)),
        ],
        (w, h),
    )
}

impl Agent {
    /// The agent over `play`, its tools and the engine's reads registered, the debug view off; with
    /// `server`, its MCP server on 127.0.0.1 too, its address and token printed and written to a
    /// token file (as engine-ecs-agent's example does).
    pub fn new(play: &mut Play, server: bool) -> Agent {
        play.world_mut().insert_resource(DebugView(false));
        let mut service = Service::new(AgentConfig::default());
        register_reads(&mut service);
        register_game_tools(&mut service, tools(play));
        let server = server
            .then(|| match McpServer::start(&service, McpConfig::default()) {
                Ok(s) => {
                    println!("agent API: {}", s.url());
                    match s.write_token_file(&service) {
                        Ok(path) => println!("token file: {}", path.display()),
                        Err(e) => eprintln!("lanternfold: no token file: {e}"),
                    }
                    Some(s)
                }
                Err(e) => {
                    eprintln!("lanternfold: the agent's MCP server didn't start: {e}");
                    None
                }
            })
            .flatten();
        Agent {
            service,
            server,
            clock: engine_host::HostClock::new(),
            shown: None,
            nodes: Vec::new(),
            shapes: Vec::new(),
            card: None,
        }
    }

    /// A way to send requests, as a transport does.
    pub fn handle(&self) -> Handle {
        self.service.handle()
    }

    /// This run's token.
    pub fn token(&self) -> String {
        self.service.token()
    }

    /// The MCP server's address, if it runs.
    pub fn url(&self) -> Option<&str> {
        self.server.as_ref().map(McpServer::url)
    }

    /// After each step: the requests served; the solids and the wanderer's box set as the scene's
    /// debug shapes (shown when the overlay is); and the card shown for the oldest waiting write,
    /// or taken away when none waits.
    pub fn after_step(&mut self, play: &mut Play) {
        self.service.serve(play.world_mut(), &self.clock);
        let shapes = engine_glue::debug_shapes(play.solids(), [play.hero().body.actor.aabb()]);
        let first = self.service.approvals().into_iter().next();
        let world = play.world_mut();
        let Some(stage) = world.resource_mut::<Stage>() else {
            return;
        };
        stage.scene.set_debug(shapes);
        let want = first.as_ref().map(|a| a.id);
        if want == self.shown {
            return;
        }
        for node in self.nodes.drain(..) {
            stage.scene.remove(node);
        }
        self.card = None;
        self.shown = want;
        if let Some(approval) = first {
            let (shapes, (w, h)) = card_shapes(&card_text(&approval));
            let middle = (SCREEN_W - CARD_MARGIN - w / 2.0, CARD_MARGIN + h / 2.0);
            self.card = Some((
                middle.0 - w / 2.0,
                middle.1 - h / 2.0,
                middle.0 + w / 2.0,
                middle.1 + h / 2.0,
            ));
            let at = [
                middle,
                (middle.0, middle.1 - 22.0),
                (middle.0, middle.1 + 32.0),
            ];
            for (k, (mesh, _)) in shapes.iter().enumerate() {
                let node = stage.scene.add(
                    Pass::Screen,
                    None,
                    CARD_LAYER + k as i32,
                    Visual::Mesh {
                        mesh: *mesh,
                        tint: Color::WHITE,
                    },
                    Transform::at(at[k].0, at[k].1),
                );
                self.nodes.push(node);
            }
            self.shapes = shapes;
        }
    }

    /// A key down: Y approves the card's request, A approves it and allows the rest of its session,
    /// N refuses it. Whether the card took the key (none shows: it is the game's).
    pub fn key(&mut self, key: Key) -> bool {
        let Some(id) = self.shown else {
            return false;
        };
        let handle = self.service.handle();
        match key {
            Key::KeyY => handle.approve(id, false),
            Key::KeyA => handle.approve(id, true),
            Key::KeyN => handle.deny(id),
            _ => return false,
        };
        true
    }

    /// The card's box on the screen (left, top, right, bottom), while it shows.
    pub fn card_box(&self) -> Option<(f64, f64, f64, f64)> {
        self.card
    }

    /// The card's shapes waiting to be loaded into the renderer.
    pub fn take_shapes(&mut self) -> Vec<(MeshId, Shape)> {
        std::mem::take(&mut self.shapes)
    }
}
