# Prompt: engine components for pop-up storybook metroidvanias and RPGs

Hand this prompt to an engineering agent working in `C:\Users\james\Desktop\SecondWindStudios\AgenticEngine`. It was written on 2026-11-17 from:
- an inventory of every engine crate, spec and roadmap item (the engine as of that date);
- what building lanternfold steps 1 to 4 showed the engine is missing.

Everything it says exists has a file path; check it before you build on it.

---

## 1. Your goal

AgenticEngine exists so that AI agents can build stylized 2D games under the owner's direction, at the quality of Hollow Knight and Ori (`SPEC.md`, "Goal").

Its showcase is **lanternfold**, a whimsical pop-up storybook metroidvania, at `C:\Users\james\Desktop\SecondWindStudios\lanternfold`:
- paper-cut layered art that folds up into view;
- bone-rigged cut-out characters;
- a lantern whose light unfolds paper platforms and opens sealed doors;
- double jump, wall jump, dash and glide, each taught before it is needed;
- creatures, a boss, save shrines, lost pages to find;
- two chapters joined by a page turn.

Pop-up storybook RPGs come after it.

Your job is to make the engine the fastest way to build **this family of games**. Every component you add must make a game like lanternfold quicker to build, harder to break or better to look at. It must be general enough that the next storybook metroidvania or RPG reuses it without changes.

Measure success like this:
- A new room in lanternfold is a data file plus art, not new Rust.
- A new creature is a rig, a behaviour tree and a hitbox table.
- An agent can prove a room has no sequence break without anyone playing it.

## 2. Rules you work under (read these first; they override this prompt)

1. **Read the engine's rules first,** then the specs for whatever you touch. The engine's rules are `AgenticEngine/CLAUDE.md`, `SPEC.md`, `DECISIONS.md` and `ROADMAP.md`; the specs are in `docs/spec/<system>.md`. Read lanternfold's `SPEC.md`, `DECISIONS.md` and `docs/plan.md` for the game's side.
2. **Make no design decision yourself.** Section 5 lists, for each component, the questions only the owner can answer.
   - Ask them before building that component.
   - Offer two to four options with one marked Recommended, and record the answer in `DECISIONS.md` with the date.
   - If you find a question this prompt missed, ask it too. Don't fill the gap.
3. **Make one change per request.** Each component below is a track of steps. Propose the steps, get approval, then build one step per change.
4. **Ask before any new dependency or build step,** and record the answer.
5. **Use TDD.** A failing test comes first, then the code, then the cleanup.
   - Every change ships with its tests.
   - Run tests only when the owner says so, and then only the affected test files.
   - Commits say which tests ran.
   - Logic stays in plain headless crates. Drawing is checked with the recording backend and offscreen renders.
6. **Keep the boundary.** The engine holds what any game of this family reuses. lanternfold holds its own content, tuning and rules.
   - When a lanternfold module moves into the engine, ask first, port it with its tests, and leave the game calling the engine.
   - Never edit lanternfold from an engine session unless the owner asks.
7. **Facts need sources.** Cite the file or page. Say "not confirmed" when you couldn't check, and label your own judgments as judgments.
8. **Each finished component gets a demo document** with real renders, per `CLAUDE.md` rule 9. Before the owner plays, say plainly what is placeholder or rough.

## 3. What already exists (don't rebuild it)

Verify each item before relying on it. "Written, not run" is noted where the specs say so.

**Foundation and time (`engine/core`)**
- Deterministic math and PCG32 random numbers.
- 33 easing curves plus bezier.
- `timeline` (Track, EventTrack, Playhead).
- `scaled_clock` (slow motion, hit-stop) and `shake` (trauma).
- `beat_grid`.
- `events`.
- `scene`: SceneStack and Director, which change scenes immediately.
- `camera`: 22 techniques, including bounds, priority regions with per-region bounds and blend time, cinematic and path modes, and zoom to fit.
- Animation:
  - `animation` (flipbook Player);
  - `skeleton`, `bone_clip` and `slots`;
  - `ik` (Aim, TwoBone, FABRIK, CCD);
  - `secondary` (Verlet cloth and hair).

**ECS (`engine/ecs`, `ecs-derive`, `ecs-agent`, `glue`, `extract`, `reload`)**
- The ECS is the expected path for games (`docs/spec/core.md`).
- It includes queries, a deterministic scheduler, relations and prefabs, reflection, saves, snapshots and rewind.
- `ecs-agent` is an MCP server that lets an agent query and edit a live world, with approvals.
- `glue` wraps the module crates as components. M6 rigs, M3 voices and the effects are not wrapped yet (`docs/spec/glue.md`).
- `reload` restarts warm and reloads systems from a dylib. It covers code and state, not assets.
- lanternfold doesn't use the ECS yet; its `src/vignette.rs` is one 2,700-line struct carried over from the bar test.

**Physics (`engine/physics`)**
- Thorson solids and actors: `Aabb`, `Actor` (`move_x`, `move_y`, `walk_x`, `ground`), and the `ActorGrid` broadphase.
- `Solids` holds boxes, a `TileMap` and `GroundLine`s.
- Slopes are walkable to 30°; steeper ones slide (built Nov 16 and 17; tests ran natively only).
- Projectiles: `cast`, `sweep`, `trajectory`, `spread`, `wind`.
- `hurt`: HurtShape, Zone and HurtCard, made for projectiles against cards.
- **What's missing:**
  - adding, removing, moving or switching a solid at runtime (`Solids::new` builds a fixed grid; lanternfold rebuilds the whole `Solids` whenever a paper fold opens or closes);
  - one-way platforms (deliberately not chosen for ground lines, Nov 16);
  - moving platforms, riding and squish;
  - triggers;
  - a melee hitbox framework;
  - a platformer movement layer.

**Behaviour (`engine/behavior`)**
- Behaviour trees with utility, cooldown and timeout nodes, and a trace.
- `path`: A* on a top-down 8-neighbour NavGrid.
- `sense`: sight, hearing, scent and alarm.
- `steer`: vehicles, flocks and herds.
- No platformer navigation (jump and fall links).

**Rendering (`engine/render`)**
- wgpu with HDR.
- Layer groups with parallax, perspective depth, depth blur and fog.
- Bloom and LUT.
- Lights: point, spot and shape lights, and light maps. GI was dropped for the paper look (Nov 16).
- Halo, glints, shafts and water.
- Particles: emitters with bursts, ribbons, collision, fire lights and GPU simulation.
- `spectacle` presets: impact, explosion, fire, magic, puff.
- Trails and smears; `rig` and `flipbook` hookups.
- `pen` (hand-drawn wobble) and `letters` (cut-paper letters).
- `tiles`: an autotiled, chunked tile layer.
- Text: MSDF and cosmic-text.
- Tools: `coverage` (overdraw), scene `lint`, and timing.
- A light under a scaled node has its radius scaled by the node. This is easy to get wrong: lanternfold's lantern glow was a fifth of its designed size until Nov 17.

**Cut-out characters (`engine/cutout`)**
- `.rig.toml` rigs with provenance.
- Picture un-mixing and feathering.
- Multi-view `Figure`.
- **The paper look is not in the engine.** Paper rims, figure and card shadows, grain, the page edge and gutter, and fold-up cards live in game code (`examples/bar-test/src/vignette.rs`, lanternfold's `vignette.rs` and `paper.rs`), by the decision of Nov 16.

**Assets (`engine/agent`, xtask `asset-*`)**
- Tools only, never run in the game.
- `doc` is a strict TOML-subset reader.
- Also: the style bible, ComfyUI recipes and runs, critics (palette, near-duplicate), contact sheets, provenance and disclosure, calibration, and the part cutter with feather.
- Atlases are packed at runtime (`AtlasBuilder`) or offline (KTX2).
- **Textures are named by hand-numbered `TextureId`s;** lanternfold hit a duplicate-id crash on Nov 17.
- There is no asset hot reload.

**Audio (`engine/audio`)**
- A mixer graph with buses and a compressor.
- `synth`.
- `spatial`.
- `sections` and `director`: adaptive music with stingers and stem curves, signed off Nov 13.
- `speech`: recorded or gibberish voices.
- The web AudioWorklet is not done.

**UI (`engine/ui`)**
- Retained screens with layout and focus.
- Widgets: nine-slice, label, button, toggle, slider, choice, scroll list, confirm, text field.
- A loading screen and a save-slot screen.
- `reveal`: typewriter text.
- `lines::LineTable`: one-language dialogue lines.
- No branching dialogue, inventory, quests, map screen, localisation or rebinding screen.

**Platform and host (`engine/platform`, `engine/host`)**
- FixedStep.
- `ActionMap` input: keyboard, gamepad through gilrs, and touch.
- `SaveStore` with versions, migration, checksum and slots.
- Viewport fit.
- winit host with quality tiers, HDR output, packs and a loader.
- A web build (WebGPU, with WebGL2 fallback) and itch packaging.
- No room streaming.

**Maps (`engine/map`, `map-editor`)**
- A top-down walkable grid in JSON, with an editor and agent-written `plan` files.
- The editor window has not been run in a real window.
- No side-on room format.

**Testing (`engine/testkit`)**
- Replay goldens, scripted input, a recording render backend, pixel goldens, and a fake clock.

**lanternfold's own work that the engine may want**
- `src/movement.rs`: run, variable jump with a tap floor, coyote time, buffered presses, double jump, wall cling and jump, dash, glide, and steep-slope sliding. Each move is gated by a learned power, with numbers in `data/movement.toml`.
- `src/map.rs`: rooms as data, with ways and their needs, and a teaching-order check. It checks declared needs, not geometry.
- `src/lantern.rs`: flare, stun, folds and doors.
- `src/paper.rs`: drawn paper cards, flare and fleck bursts, and the pop overshoot curve.
- `src/shots.rs` has the headless modes:
  - `lantern`: a scripted run with frames saved;
  - `probe`: jump heights against an obstacle;
  - `breach`: tries to get past a lock without its key.

## 4. Evidence: what building lanternfold steps 1 to 4 showed

Each component in section 5 answers at least one of these. Where a cause was confirmed during the work, it is given.

- **Bugs the engine could have prevented:**
  - **The lantern's light was the wrong size.** Its radius was scaled by its node, and was set each frame without dividing it back (fixed Nov 17).
  - **Paper steps were drawn 80 units off their collision boxes.** The sprite was anchored at its corner but placed from its middle. The owner saw the wanderer "stop a good bit before the wall."
  - **The wanderer's feet sank into paper platforms.** The game's slope-settle code only knew the floor and the mound, not the paper it stood on.
  - **Hand-numbered texture ids collided** and crashed loading.
  - **A quick tap of jump couldn't clear the first step.** A held jump could, so the scripted run passed and the owner got stuck.
  - **A sealed door could be climbed over** with chained wall jumps. Locks with open sky above them can always be bypassed.
- **Workarounds:**
  - **Solids rebuilt from scratch** whenever a fold opens or closes.
  - **One giant game struct** where rooms should be data.
  - **Sounds reused for unrelated events**, because there is no sound-event library.
  - **Placeholder paper pieces drawn in code**, because there is no paper-prop recipe in the pipeline.
- **Questions with no tool to answer them:** "Can every room be crossed with only the moves taught so far, and only by the intended route?" `src/map.rs` checks the declared needs, not the actual geometry.

## 5. The components

The tracks are in the order that unblocks lanternfold's remaining steps soonest:
- step 5 is creatures;
- step 6 is chapter 1's rooms;
- step 7 is the page turn and chapter 2;
- step 8 is the save shrine, HUD, pause screen and map;
- step 9 is the boss;
- step 10 is the finale;
- step 11 is sound;
- step 12 is the measure and the show.

Propose your own order if you see a better one, with the reason. For each track you'll find what it is for, what it covers, how it's proven done, and the questions to ask before building.

### A. Debug view for collision and art (first: it prevents a whole class of bugs)

**For:** seeing at once whether what is drawn matches what collides. Agents and the owner both need this.

**Covers:**
- A toggleable overlay, drawn in the world pass:
  - actor boxes, solid boxes, tiles, ground lines and slope tiles;
  - hurt and hit shapes;
  - trigger areas;
  - camera bounds and regions;
  - light radii and cores (in world units);
  - each sprite's anchor and bounds.
- A frame-step and slow-motion control.
- A headless "drawn versus solid" lint: for every node tagged as the picture of a solid, it reports any gap between the drawn bounds and the collision box beyond a tolerance.

**Done when:**
- The overlay draws through the recording backend in tests.
- The lint, run on a scene with the 80-unit anchor bug rebuilt on purpose, fails, and passes once fixed.

**Ask:**
- Which key toggles it, and is it in release builds?
- The lint's tolerance.
- Whether the overlay is part of `render` or `testkit`.

### B. Dynamic collision: solids that change, one-way, moving, triggers, ledge help

**For:** paper that folds, doors that open, platforms that move, rooms that react. Lanternfold needs all of these by step 6.

**Covers:**
1. **Runtime solids.** Add, remove, enable or disable, and move a box by handle without rebuilding `Solids`. Grid cells update incrementally. Keep it deterministic, and test it against a full rebuild giving the same answers.
2. **One-way platforms.** Solid from above only, with drop-through on down plus jump. This was not chosen for ground lines on Nov 16, so ask whether it is now wanted for boxes or tiles.
3. **Moving solids.** Riders are carried, actors are pushed, and an actor squeezed between solids gets a squish callback (Thorson's model, which the physics already follows). Covers paper bridges, lifts and the boss's arena.
4. **Triggers and sensors.** Areas that report enter, stay and exit for actors by layer and mask, for room exits, pages, tutorial pages and the boss start.
5. **Movement assists**, each a tuning value, off by default:
   - corner correction (nudge past a ledge corner by a few units);
   - a climb-up onto a ledge the jump just missed;
   - surface tags (no-cling, slippery, hazard) on any solid.

**Done when:**
- Each has logic tests and a replay test.
- lanternfold's folds and door can drop their rebuild-everything code.

**Ask:**
- One-way platforms: yes or no, and on which solids.
- How moving platforms carry riders (velocity inherit versus position delta).
- The squish response.
- Each assist's default.
- Whether clinging needs a minimum wall height.

### C. The platformer controller, in the engine

**For:** every metroidvania needs the same moves; lanternfold already has a tuned version.

**Covers:**
- Port lanternfold's `movement.rs` with its tests, if the owner agrees (rule 6): run, variable jump with a tap floor, coyote and buffer, double jump, wall cling and jump, dash, glide, and steep slides.
- Powers and gates stay data.
- Add:
  - hooks for new moves (a ground pound, a grapple, swimming, ladders), without building them;
  - a tuning file that reloads while running;
  - a reach report for any tuning: heights, gap widths and arcs. lanternfold prints one already.
  - an arc preview drawn in the debug view.

**Done when:**
- lanternfold runs on the engine controller with identical replay hashes.
- Changing a value in the tuning file changes play without a restart.

**Ask:**
- Whether to port it, or leave it in the game and build only the hooks.
- Which future moves to plan hooks for.
- Hot reload's scope (desktop dev only?).

### D. Reachability and sequence-break checker

**For:** "only that movement taught can overcome the obstacle" (the owner, Nov 16), proven by machine.

**Covers:**
- A solver that takes room geometry (solids, folds and doors with their states), a movement tuning and a set of powers. It returns which areas and exits are reachable.
- Built on the controller's actual physics: search over simulated inputs, with sampled jumps, holds, dashes and wall jumps.
- Reports:
  - every gated way crossable without its key (a sequence break);
  - every intended way that can't be crossed with its key (a softlock);
  - any reach above the room's ceiling or out of its bounds.
- It feeds lanternfold's `map.rs` teaching check, so the check covers geometry, not just declared needs.
- A headless "bot playtest" mode, the general form of lanternfold's `probe` and `breach`: scripted rhythms against a target, with a printed report.

**Done when:**
- Run against lanternfold's try-out pieces before the Nov 17 fix (the 340-high door), it reports the breach.
- After the fix, it reports none.
- It finds the tap-jump softlock from before Nov 17.
- It is deterministic and fits a time budget per room.

**Ask:**
- The search method (exhaustive over a coarse input grid, a sampled random search, or both).
- The time budget per room.
- Whether it runs in CI or on demand.

### E. Side-on rooms and chapters as data, with streaming

**For:** step 6 onwards. Fourteen rooms can't each be Rust.

**Covers:**
- A side-on room format, read with `engine_agent::doc` or another format the owner picks. It holds:
  - size and chapter;
  - layer cards with depth, pictures and hinges;
  - solids, ground lines, slope tiles, one-way and moving platforms;
  - entities with properties (creatures, folds, doors, pages, shrines, lights, emitters);
  - triggers and exits to neighbouring rooms;
  - camera regions and bounds;
  - music and ambience state.
- A loader that builds the scene, the solids and the ECS entities from it.
- Rooms joined edge to edge in a chapter, streamed in and out around the camera within a memory budget, under one continuous camera.
- Lint: overlapping solids, exits that don't match, entities outside the room, missing art.
- An agent-writable plan form, like `map-editor`'s `plan`.
- Optionally, extend `map-editor` to side-on rooms.

**Done when:**
- lanternfold's room 1 loads from data with the same picture (a pixel golden) and the same replay hashes as today.
- Two rooms stream across a boundary with no hitch over budget.

**Ask:**
- The file format.
- Whether rooms are hand-placed data, agent plans, or an editor.
- The streaming budget and how many rooms stay loaded.
- Whether `engine-map` is extended or a new crate is made.

### F. The paper and pop-up kit, in the engine

**For:** the look this family of games is built on. It is now spread across bar-test and lanternfold game code.

**Covers:**
- Fold-up cards: the hinge, standing as it nears the screen, the fold band, flat slivers, and shadows that fold along.
- Paper rims and drop shadows made from any picture, at load.
- The grain overlay; the page edge and gutter.
- **Pop-up mechanics as one primitive:** a hinged piece that stands, swings, slides or opens like a page, with an overshoot spring and a tremble. lanternfold's folds, bridges and doors should all become it.
- Paper particles: flecks, torn scraps and folded wings, as particle art.
- Procedural paper cards for prototyping (cream, deckled ink edge, creases), like lanternfold's `paper.rs`.

**Done when:**
- bar-test and lanternfold draw the same frames through the engine kit (pixel goldens).
- A new pop-up piece is one data entry.

**Ask:**
- Whether to reverse the Nov 16 decision that the paper look stays in game code.
- Which crate it goes in (`render`, `cutout` or a new `popup` crate).
- The spring's default overshoot.

### G. Page turn and transitions

**For:** the turn between chapters (lanternfold step 7), and storybook transitions in every later game.

**Covers:**
- A transition layer over `SceneStack`, which today changes scenes immediately:
  - a page turn (the page curls, the next spread is revealed, and the pop-ups fold flat and rise again);
  - a fade;
  - an iris onto a point.
- Scenes on both sides render during the turn.
- Input is locked or held through it.
- Engine code or game code was left open in lanternfold's plan, step 7.

**Done when:**
- A page turn between two scenes renders through the recording backend.
- It holds 60 fps at 1080p within the gate budgets.

**Ask:**
- Engine or game code.
- How the page turns: a 2D mesh curl, a fold along a line, or another look (offer stills).
- How long it lasts, and whether it can be skipped.

### H. Combat kit: hitboxes, health, stun, knock-back

**For:** creatures (step 5), the boss (step 9), and any action RPG.

**Covers:**
- Hit and hurt shapes per animation frame or bone, read from data alongside the rig's clips.
- Health, damage, invulnerability windows, hit-stop (`scaled_clock`), knock-back, stun, death.
- Area effects shaped like the lantern's flare: a ring from a point with a reach test against shapes.
- Responses per creature from data, such as: "stunned by the flare", "drawn to light", "only hurt while stunned".
- Contact damage with a safe time.

**Done when:**
- lanternfold's beetle runs on it with the same behaviour as today (replay).
- A second creature differs only in data.

**Ask:**
- Whether the wanderer has health beyond lives.
- How the boss's phases change its hit shapes.
- Whether damage numbers are ever shown.

### I. Creatures that move in platformer worlds

**For:** step 5's new creatures and the boss.

**Covers:**
- A platformer navigation graph built from room geometry: walk edges, jump and fall links sized to a creature's own movement, and fly zones.
- Path following that uses the creature's movement.
- Creature behaviour trees bound through `glue`.
- A **boss sequencer**: phases, attack patterns as timelines, telegraphs, arena locks (using triggers and moving solids), and phase changes on health.

**Done when:**
- A walking creature paths across gaps in a test room.
- A two-phase test boss runs a scripted fight in a replay test.

**Ask:**
- Which creature movement kinds are needed (walk, hop, fly, cling to ceilings, burrow).
- The boss sequencer's data shape.

### J. Progress, saves and the map screen

**For:** step 8: the save shrine, the lost pages, the powers learned, and the map.

**Covers:**
- Game state as data: flags, the powers learned, collectibles, rooms visited, doors opened, bosses beaten.
- Saving and loading it through `SaveStore` slots and the ECS save, with versioned migrations.
- Save points that also restore position and the room.
- An automatic map built from the rooms' shapes: rooms revealed as visited, markers for shrines, pages and locks, and fog of war.

**Done when:**
- A save mid-chapter, quit, and load returns the same state hash.
- The map screen renders from room data alone.

**Ask:**
- The save shrine's form (left Open in lanternfold's `SPEC.md`).
- Whether the map is bought, found or always on.
- What the map draws (outlines or painted pages).
- How many save slots.

### K. Story, dialogue and RPG systems (for the RPGs that follow)

**For:** pop-up storybook RPGs; lanternfold uses only a little of it.

**Covers:**
- A dialogue graph: nodes with lines from `LineTable`, choices, conditions on flags, effects that set flags, speakers and portraits, and `reveal` typewriter text with `speech` voices.
- Localisation: string tables per language with fallback and an overflow lint. Today the docs say English only, so ask.
- Inventory and items.
- Quests with steps and conditions.
- Shops.
- Character stats.
- Each is a plain crate with ECS glue.

**Done when:** a two-branch conversation that sets a flag, unlocks a quest step and gives an item replays to the same state hash.

**Ask:**
- Which of these to build now and which later.
- Localisation: yes or no, and which languages.
- The dialogue file format.
- How inventory and stats are shaped. These are design decisions for the first RPG.

### L. Cutscenes and the pictured-page tutorials

**For:**
- the pictured pages lanternfold teaches with (decided Nov 16: a small pop-up picture shows the move and its button, with no words);
- the boss's entrance and the finale, where the giant carries the wanderer out.

**Covers:**
- A sequencer over `core::timeline` that drives:
  - camera shots (the cinematic and path modes exist);
  - rig clips, IK targets and pop-up pieces;
  - dialogue lines, sounds and music states;
  - input lock and skipping.
- Authored as data.
- A **tutorial page** primitive: a pop-up card showing an animated mini-figure doing the move, with the button glyph for the current device (keyboard or pad).

**Done when:**
- A scripted cutscene replays to the same hashes.
- The tutorial page shows the right glyph when the device changes.

**Ask:**
- Whether cutscenes can be skipped.
- The tutorial page's art route (drawn in code or generated).
- Where glyph art comes from.

### M. Storybook UI and accessibility

**For:** the HUD, the pause screen, settings, rebinding and the map (step 8), all in the paper style.

**Covers:**
- A paper UI theme for the existing widgets: torn edges, ink outlines, pop-up open and close.
- A HUD made from data, such as lantern lives and a charge meter.
- A pause screen; a settings screen.
- A **rebinding screen**, plus serialising bindings: `ActionMap` can bind at runtime, but it can't unbind or save bindings.
- Accessibility:
  - subtitles for voiced lines;
  - reduced motion (shake and flashes; flares can be bright);
  - colour-safe palettes for the UI;
  - hold or toggle for held actions (glide);
  - UI text size and scale (these exist).

**Done when:** each screen renders through the recording backend and is driven by keyboard, pad and touch in tests.

**Ask:**
- Which accessibility options ship.
- The UI art route.
- Whether there is a pause menu and what it holds.

### N. Sound events and music per room

**For:** step 11. lanternfold reuses jump and land sounds for the flare, paper and doors.

**Covers:**
- A sound-event library: named events with variations, pitch and volume spread, cooldowns and priorities, chosen by surface or material (paper, moss, root, stone).
- A generation recipe in the pipeline for paper sounds: folds, rustles and tears.
- Music and ambience states per room and chapter, through the existing `director`, with crossfades on room change and the page turn.

**Done when:**
- Every lanternfold event has its own sound.
- The director changes state across a room boundary in a replay test.

**Ask:**
- The sound sources (generated, recorded, synthesized).
- Footsteps per surface: yes or no.
- The music for each chapter (Open in lanternfold's `SPEC.md`).

### O. Light as gameplay

**For:** lanternfold's whole idea (light unfolds paper and opens seals), and any game whose lights matter to play.

**Covers:**
- Lights given in world units whatever their parent node's scale, so the Nov 17 bug can't happen.
- A gameplay query, "how lit is this point or shape, by which lights", that matches what is drawn. Folds and creatures would ask it instead of using separate radius numbers.
- Emissive props.
- Light-reactive materials, such as paper that glows warmer where lit.

**Done when:** the query agrees with the rendered light at test points within a tolerance, and lanternfold's folds use it.

**Ask:**
- Whether gameplay light follows the drawn light exactly or a simpler model.
- Whether shadows block it.

### P. Assets by name, generated rooms and hot reload

**For:** removing hand-numbered texture ids, and making room art in volume.

**Covers:**
- An asset registry with typed handles by name, built from packs. Duplicates are errors at build time, not at load.
- Reloading art and data files while the game runs (desktop dev).
- Pipeline recipes for this family of games:
  - paper props (platforms, bridges, doors, seals, signs);
  - card scenery per chapter (trees, roots, fungi);
  - creature rigs;
  - the pictured tutorial pages.
- These go through the existing critics, contact sheets and provenance.

**Done when:**
- lanternfold loads with no hand-numbered ids.
- Editing a PNG or TOML changes the running game.
- One recipe turns out a paper platform the owner keeps.

**Ask:**
- The handle naming scheme.
- Hot reload's scope.
- Which recipes come first.
- The models (Open in the engine's `SPEC.md`).

### Q. Agent tools for playtesting and review

**For:** agents verifying their own work in motion, not just in stills (the owner's rule, Nov 15).

**Covers:**
- A general headless play tool, from lanternfold's `shots` modes:
  - scripted inputs as data;
  - conditions such as "jump when blocked" and "flare when the beetle is ahead";
  - frames saved at events;
  - contact sheets;
  - a printed event log.
- `ecs-agent` tools for the new systems: list rooms, teleport, set powers, toggle the debug view, run the reachability checker.
- A "say what's rough" report: what is placeholder art or reused sound, and what is untested.

**Done when:** an agent can reproduce the "can't get past the first block" report from Nov 17 with one command and see the cause in the debug view.

**Ask:** which of these become `xtask` commands and which become MCP tools.

## 6. Constraints that hold throughout

- **Determinism:** the same inputs give the same state hashes (testkit replay), natively.
- **Performance:** 1080p at 60 fps on the phone floor, and the gate budgets in `DECISIONS.md`. lanternfold's measure (GPU 0.57 ms at 1080p; phone memory 331.1 of 333.8 MiB) leaves almost no memory headroom, so state each component's memory cost.
- **Native first:** design for native at full quality, then say what fits on the web.
- **Agents author by data:** prefer data files an agent can write and a lint can check, over code.

## 7. What to do first

1. Read the files in section 2.
2. Verify section 3 against the code and report any difference.
3. Propose the order of the tracks, with reasons. Mark which lanternfold steps each one unblocks.
4. Ask track A's questions.
5. Build nothing until the order is approved.
