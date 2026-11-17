# lanternfold: build plan (approved Nov 16)

Each step ends with a commit (local only), a short note of what ran, and, where it shows something, stills and a build to play. Open design points are asked when their step is reached, not guessed. Steps are built through without stopping between them once the plan is approved, asking only at open design points.

## What the engine already has, and what this shows off

- **Rendering:** layer groups with depth, parallax, fog and blur; HDR, lights (point lights, fire lights from particles), bloom; particles, simulated in world space; bone rigs with slots, IK and secondary motion (the cloak); the paper-cut and fold-up look from the bar test.
- **Physics (`engine-physics`):** solids and actors, sweeps and casts, hurtboxes, projectiles.
- **Behaviour (`engine-behavior`):** behaviour trees, steering, senses, paths.
- **Audio:** the mixer, the score's director (sections that follow danger), spatial sound.
- **UI and saves (`engine-ui`, the host's saves).**
- **The agent pipeline (M15):** recipes, contact sheets, provenance, the part cutter and its feather, critics.

Where the game needs something a second game could use unchanged (a page-turn transition, perhaps a room-graph checker), that is engine work: I stop and ask before it is built.

## Steps

1. **The repo and the first room.** Cargo project with the engine as a path dependency (pinned as harvest-1621 pins it), a window, and the bar test's forest brought over as the first room: its art copied with its provenance into `art/`, its scene code adapted. Plays as the bar test does.
2. **Rooms and the map as data.** Each room a data file: its solids, its scenery cards, its doors, the moves its obstacles need. Chapters of rooms joined edge to edge under a continuous camera. **The teaching check:** a test walks the map in the order the player can and fails if any obstacle needs a move not yet taught.
3. **Movement on the engine's actors.** Run, jump, coyote time and buffered jumps moved onto `engine-physics`, then each move as it is earned: double jump (paper wings), wall jump (cling and leap), dash, glide (the cloak spread). Each with its pose on the wanderer's rig and its tuning in data.
4. **The lantern.** The flare (light burst, stun, knock-back, a cooldown shown on the lantern). The paper power: folded paper that pops up into platforms and bridges where the lantern's light reaches, and light-sealed doors.
5. **Creatures.** The thorn-beetle on a behaviour tree; two or three new creatures made through the pipeline (Open: which), each answering the flare differently.
6. **Chapter 1, the Dusk Wood.** Its rooms built, art made through the pipeline, abilities placed and taught.
7. **The page turn and chapter 2, the Roots Below.** The turn between chapters (asked first: engine or game code), and the second chapter's rooms and art.
8. **The save point, the HUD, the pause screen and the map.** (Open: their form.)
9. **The boss.** A great paper moth drawn to the lantern (Proposed), fought with flare timing and the moves.
10. **The finale.** The forest giant carries the wanderer out.
11. **Sound and music** for both chapters, the boss and the finale, through the score's director.
12. **The measure and the show.** Frame times and memory against the bar test's budgets, a demo document with real stills, a playable build, an independent review against the owner's reference frames.

## Decided with the plan

- The area: two chapters, about 14 rooms; the order abilities come in: the flare, the paper power, double jump, wall jump, dash, glide (`DECISIONS.md`, Nov 16).
- Still Proposed: how each move is taught (a room where it is found and safe to try, a room that needs it, then rooms that combine it with earlier ones), asked at step 2.

## Progress

- **Step 1, done (Nov 16):** the bar test's code, art (masters, rigs, recipes, templates, the bible; not its generated takes) and rig tests copied in and renamed; the engine as path dependencies, the engine's `Cargo.lock` as the seed, its toolchain and clippy settings; masters in Git LFS as harvest-1621 keeps them. `lanternfold-shots stills` matches the bar test's stills exactly (mean difference 0 at steps 120, 385, 900 and 1240); `asset-check art` finds no problems.
- **Step 2, done (Nov 16):** the map as data (`data/map.toml`: the moves in order, the 14 rooms, the ways and what each needs, the six pages), read by `src/map.rs` with the engine's TOML-subset reader; **the teaching check** (`Map::check`) walks the map in waves and reports a wave learning no move, two at once or out of order, an unreached room or page, a move nothing needs, a page open on the first visit, and a room from which the finale can't be reached. `lanternfold-shots map` prints the walk: one move a wave, in the decided order, all 14 rooms reached, 0 problems. Tests in `tests/map.rs`, not run (rule 6). The rooms' shapes and the continuous camera across them come with their geometry in step 6; whether each obstacle's shape truly needs its moves is checked against the movement's reach in step 3.
- **Step 3, done (Nov 17):** the movement on the engine's actors (`src/movement.rs`, its numbers in `data/movement.toml`, the builder's first tuning for a tight, Hollow Knight-like feel, to be set in play): run, a jump whose rise is cut when jump is let go, a faster fall, coyote time and a buffered press; and, each only once learned, double jump (a burst of paper at the feet), cling-and-slide wall jump, a horizontal dash once per air (paper scattered behind), and glide on a held jump; a slope over 30° slides. The first room's ground is the floor and the mound traced from its picture as one engine ground line (slopes were added to `engine-physics` first, AgenticEngine c416af2). The figure leans and sets its arms for each move. `lanternfold-shots map` prints the moves' reach: a jump rises 270 and crosses 277; with a double jump 470 and 449; with a dash 541; with a glide 839. `LANTERNFOLD_MOVES=all` turns every power on to try them before the rooms that teach them exist. Tests in `tests/movement.rs`, compiled, not run.
- **Step 4, done (Nov 17):** the lantern (`src/lantern.rs`, its numbers in `data/lantern.toml`, the builder's first tuning; drawn by `src/paper.rs`), as the owner chose (`DECISIONS.md`, Nov 17). **The flare** on F or C, the west button: a tap throws a ring of light 130 out from the lantern's glass (a warm flash, a ring swelling out, streaking sparks, flecks of paper); the beetle, if reached, is stunned 1.5 s, driven back along its ledge, tipped up and trembling, and harmless while stunned; the lantern's light drops to a third and swells back over 1.2 s, with a glint when it is full. **The paper power:** folded paper within 300 of the lantern unfolds over 0.35 s, springing past full and settling; out of the light it trembles, then folds back after 1 s. A step stands up from its foot; a bridge swings down from upright. Unfolded paper is solid (the solids are rebuilt when what blocks the way changes; a piece doesn't take hold while the wanderer is inside it). **Light-sealed doors:** a gold seal glowing and pulsing; a flare reaching it breaks it in a puff of paper and the door swings open like a page, for good. The cards are drawn in code for now (cream paper, an inked deckled edge, creases, the seal); painted art comes with the rooms. With `LANTERNFOLD_MOVES=all` the first room has try-out pieces: two paper steps, a bridge off the second, and a sealed door past it. `lanternfold-shots <folder> lantern` plays them scripted and saves frames. Also fixed: the lantern's light was reset each step without dividing by the rig's scale, so in play its glow was about a fifth of its designed size. Tests in `tests/lantern.rs`, compiled, not run.

## The ECS port (decided Nov 17)

The game moves onto the engine's ECS in steps P0 to P7, each keeping `tests/parity.rs`'s hashes (`DECISIONS.md`, Nov 17, "The game moves onto the engine's ECS"); built by an AgenticEngine session, alternating with the engine's track B.

- **P0, done (Nov 17):** `tests/parity.rs`, the try-out run and a plain walk hashed every 100 steps, goldens recorded from the `Vignette` struct.
- **P1, done (Nov 17):** `src/world.rs`, `Play`: an `engine-ecs` world with the `Vignette` as one resource stepped by one system; the host's `VignetteGame` and the parity harness step it.
- **P2, done (Nov 17):** the wanderer on an entity: `vignette::Wanderer` (its state, the movement's tuning and powers, skeleton, clothes and rig) as a component, the step split into three systems, `begin` (the clocks and the restart), `move_wanderer` (its movement) and `finish` (the rest, given the wanderer); `Play` reads it (`hero()`, `wanderer()`, `danger()`) and, until P7, derefs to the vignette for its other state; `lanternfold-shots` steps `Play`.
- **Art, started (Nov 17):** the art session (`docs/art-prompt.md`; answers in `DECISIONS.md`, "The art session", rounds 1 to 4). Five asset classes and the `roots-below` place added to the bible; `art/manifest.toml` lists the 41 assets, approved as the working list, open points marked ASK. The style-lock batch (a paper moth, the shrine unlit, a Roots Below root wall) and Tallow in three outfits are on the `style-lock` and `tallow` contact sheets for the owner's keeps. `asset-check`: 72 recipes, no problems.
- **P3, done (Nov 17):** the thorn-beetle on an entity: `vignette::ThornBeetle` (its state, skeleton, clips and rig) as a component; the step's finish split around a `step_beetle` system (`finish_before_beetle`, then `step_beetle`, then `finish_after_beetle`), so five systems run in order; `Play::beetle()` and `thorn_beetle()` read it.
- **P4, done (Nov 17):** the forest giant removed rather than ported (`DECISIONS.md`, Nov 17, "The ECS port, P4"): its rig, clips, waking, flower light, sounds (breath, groan, the bow and its stinger), its shots mode, `src/forest_giant.rs`, `tests/forest_giant.rs` and its art and recipes (40 files). The ending stays: standing still at the end wall starts it, night falls and the screen fades; a silent `Sound::Nightfall` now starts the score's and the bed's fade into the night, which the bow did. The parity goldens are recorded again.
