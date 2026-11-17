# Prompt: make every art asset for the lanternfold tech demo

Hand this whole file to a new Claude Code session. It was written on 2026-11-17 from:
- lanternfold's repo (`SPEC.md`, `DECISIONS.md`, `docs/plan.md`, `art/`);
- the design document;
- AgenticEngine's asset pipeline (`docs/spec/agent.md`, `docs/design/bar-test.md`, engine `DECISIONS.md`).

Every fact below has its source. If one doesn't match what you find, stop and tell the owner; don't work around it.

---

## 1. Your goal

Make every piece of visual art the lanternfold tech demo needs, so that when the engine work is finished the game can be built without waiting on art.
- **Quality comes first:** the demo's bar is Ori and Hollow Knight quality, and a polished demo with no placeholders (design document, "Acceptance").
- **Same look as the bar test:** every asset must sit in the bar test's pop-up storybook look so seamlessly that no one can tell it was made later.
- **Ready for the builder:** every asset must arrive with what a builder needs to drop it in: its file, size, pivot, scale, layer and purpose.

**The design document is the source of truth for what the game contains.** It is the Claude Doc "lanternfold: Design Document", https://claude.ai/artifact/Hxea9cmiF3i3PLEy3N5Hs5. Read it with the Claude Docs tools (load the docs skill first). It is backed by lanternfold's `DECISIONS.md`, whose 2026-11-17 rows ("The design session", rounds 1 to 32) hold each answer word for word. Where the design document, `SPEC.md` and older rows differ, the newest dated decision wins; if that is unclear, ask.

## 2. Rules (they override anything here that conflicts)

1. **Read these first:**
   - `C:\Users\james\Desktop\SecondWindStudios\lanternfold\CLAUDE.md`, `SPEC.md`, `DECISIONS.md` and `docs/plan.md`, then the design document;
   - AgenticEngine's `CLAUDE.md`, `docs/spec/agent.md` (the whole asset pipeline) and `docs/design/bar-test.md`;
   - engine `DECISIONS.md` rows about M15 and the bar test's art.
2. **Make no design decision yourself.**
   - Anything the design document marks **Open**, or doesn't cover, is asked before you make it. This includes a character's look, a creature's anatomy, a room's set piece, an icon's subject, how many of a thing, and which views or poses.
   - Ask with two to four concrete options, one marked Recommended, with a sentence each. For a look, prefer showing takes on a contact sheet to describing them.
   - Record each answer in lanternfold's `DECISIONS.md` with the date and the options not chosen. Update the design document too, if the owner wants that (ask once).
3. **Who picks.**
   - The owner keeps or rejects takes on the contact sheets unless they have handed a choice to you. On Nov 15 they let the builder pick some fills (engine `DECISIONS.md`, "M15: the builder may pick fills").
   - Ask, per kind of asset, whether you or they pick. Never assume a past hand-over covers new kinds.
   - A builder's pick is recorded as one, by `cargo xtask asset-pick`.
4. **Only through the pipeline.** Every picture goes through M15: a recipe, `cargo xtask asset-run`, provenance, critics, a contact sheet, a recorded keep.
   - Never hand-paint, edit or retouch a master outside the pipeline.
   - Never save an unlogged file under `masters/`.
   - The masters check rejects anything else, and the ship gate (`cargo xtask asset-ship-check`) must pass at the end.
5. **No engine code, and no game code unless asked.** Your work is in `lanternfold/art/` plus a manifest (section 7).
   - If an asset needs a pipeline feature that doesn't exist, stop and ask. Examples: a new template, a new critic, or the cutter doing something new.
   - Engine changes belong to the engine sessions.
6. **The repo:**
   - local only, never pushed;
   - masters in Git LFS (`.gitattributes`);
   - `variants/` ignored;
   - commit in small steps with clear messages, each ending with the attribution lines your session's instructions give.
7. **Tests:** run none unless the owner says so (lanternfold `CLAUDE.md`).
8. **Commands run in the foreground, never as background shells.** The contact sheet's server may run as its own process.
9. **The GPU is shared.** Another session's ComfyUI can hold about 12 GB and slow everything badly. Check what is running before a long run, and tell the owner if something else holds the card.
10. **Show the owner things in Chrome** (pages, sheets, stills) on the dev box; files sent to them haven't reached them.
11. **Say plainly what is rough** before the owner looks: placeholders, a weak fill, an unpicked row.
12. **Facts need sources:** cite the file or page, and say "not confirmed" when you couldn't check.

## 3. The style, locked

The bar test's look is two layers. You make only the first.

**Layer 1, the paintings: your job.**
- **The style** (engine `DECISIONS.md`, 2026-11-15, "everything repainted in ink and watercolour"; the owner chose it over a luminous painterly look and over cut-paper gouache).
- **Every image prompt starts with exactly this text:**

  > an ink and watercolour storybook illustration on textured cream paper, fine confident ink linework, loose transparent watercolour washes, visible paper grain, muted indigo, teal and moss palette with warm amber accents

  Then comes `side-on 2D game art` where it fits, then the subject. End with `isolated on a plain flat light grey background, no ground, no shadow` for anything cut out. Copy the bar test's recipes in `art/recipes/` as working examples (for example `backdrop/bt-ink-trunk.recipe.toml`, `character/bt-wanderer-dressed-ink.recipe.toml`).
- **The usual negative prompt:** `photograph, 3d render, lettering, watermark, frame, signature, cropped, background scenery`, plus what the subject needs (`multiple trees`, `people, animals`, `different pose, moved`).
- **Model:** FLUX.2 klein base 4B through ComfyUI, with the templates in `art/templates/`:
  - `flux2-klein-base-4b-cutout` for new cut-out pieces;
  - `-edit-cutout` to repaint or vary a kept picture while holding its pose;
  - `-inpaint` and `-inpaint-full` for joint fills;
  - plain `flux2-klein-base-4b` for opaque pieces such as the sky.

  This is the bar test's model. harvest-1621 uses SD 3.5 Large; don't mix them, since the owner saw two models' styles clash (engine `docs/spec/agent.md`, "The model test's run"). Every weight a template loads must be in `templates/weights.toml`.
- **Palette:** `art/bible.toml`'s 16 approved colours and rules (palette.near 0.06, share_within 0.70, lightness 0 to 0.984, max chroma 0.161, pure black up to 1.02%, pure white up to 0.03%). They were calibrated from the ink-and-watercolour picks on Nov 16. The Roots Below is eerier, and its art may need colours the palette lacks. Then ask before adding or loosening any rule, and propose it with measurements (`cargo xtask asset-calibrate --preview`).
- **Forbidden:** no prompt, brief or asset name may name or lean on Ori, Hollow Knight or their characters and places (`bible.toml`, `forbidden_work`). Everything is original.

**Layer 2, the pop-up book: the engine and game code, not you.**

These are added at load and at draw time (`docs/design/bar-test.md`, "The scene"; lanternfold `src/vignette.rs` and `src/cutout.rs`):
- the cream paper rim round every cut piece;
- the soft drop shadow behind each piece;
- the fold-up of scenery and creatures as they come on screen;
- the depth cards, fog and blur;
- the paper grain over the view;
- the book's page edge and gutter;
- the lighting (the lantern's point light, glows, bloom);
- the particles.

**So never paint into a picture:**
- a paper rim or white border;
- a drop shadow or cast shadow;
- a fold crease or "pop-up" tab;
- a glow halo meant to be the light;
- the book's edge;
- the ground under a free-standing piece.

Painting them in would double them, and was the cause of past seams. The rule is your reading of the bar test's code; confirm it with the owner in your first round of questions.

**Cut-outs** come from the `-cutout` templates (BiRefNet general). The owner accepted their edges as they are (Nov 11, "cut-outs are fine as they are"). The grey background is how the cutter and loader tell ground from subject, so keep it plain and light grey.

## 4. How a character is made (the bar test's method; follow it)

From `docs/design/bar-test.md` ("The part cutter", "The thorn-beetle", "The forest giant") and engine `docs/spec/agent.md` ("The part cutter", "The cut-out rig"):

1. **Generate the whole figure** in a rest pose, side-on, on grey, many takes. The owner (or the builder, if handed) keeps one.
2. **Write its rig file,** `art/rigs/<id>.rig.toml`: the kept master by path and SHA-256, and its parts front to back, each with an outline polygon, pivot and parent. Add `exclude`, `extend` (area shown only in motion) and `feather` where needed. Joints with no picture are `[[joint]]`s.
3. **Cut it** with `cargo xtask asset-parts <art> <rig id>`. Each part becomes a derived master with its hidden region left to paint.
4. **Fill the hidden regions,** one recipe a part:
   - **Holes at the silhouette's edge** use `-inpaint`, seeded, repainting from step 8 of 20.
   - **Large holes inside a part** use `-inpaint-full`, from noise.
   - **No reference conditioning.**

   The cutter already crops each part and scales it up to about 1024.
5. **Lessons already paid for:**
   - Keep knee and hip outlines narrow, so the model doesn't paint the ground into corners.
   - Stop a hole's outline where the part's own silhouette stops.
   - Judge a fill rendered in the pose that shows it, in motion, not at rest.
   - Seams over a part behind get a `feather`; a feathered pixel needs paint behind it.
6. **Animation clips are code,** written when the game is built. But the art must allow every motion the design calls for. List each character's motions from the design document, and plan its parts and joints to cover them; ask where motions are unclear.
7. **Restyling a kept picture** (to change it while keeping its pose) uses `-edit-cutout` with the kept master as its `reference`. That is how the bar test's characters were moved to ink and watercolour without redoing their rigs.

## 5. What exists already (reuse; don't redo without asking)

`art/` holds the bar test's kept art (`art/masters/`, logs beside each):
- **Dusk-forest backdrop pieces:** sky, far trees, trunks, mound, ground strips, bushes, near foliage, in both the earlier style and the `ink` style. The game draws the `ink` ones; check `src/vignette.rs` for which are used.
- **The wanderer** (body and clothes rigs, with fills).
- **The thorn-beetle** (14 parts).
- **The forest giant** (4 parts).
- **Music recipes** (`art/recipes/music/`).

**Questions about these:**
- **The forest giant** has been removed from the demo (Nov 17, round 16). Its art stays in the repo unless the owner says otherwise; ask before deleting anything.
- **The wanderer** is being redesigned. Tallow now holds a staff, with the lantern hanging from it on a short chain (round 4). His new look comes from takes the builder generates for the owner to pick from (round 25). Ask whether to start from the old wanderer via `-edit-cutout` or from new takes. The old rig won't fit a staff; ask before replacing it.
- **The thorn-beetle** stays (it is in the creature table). Ask whether its art needs any change.

## 6. The asset list

This is the list as the design document stands on Nov 17. **Your first job is to turn it into a manifest** (section 7), with counts and sizes, and get the owner's approval before generating anything.

Items marked **(ask)** need a design answer first. Where the design says the builder proposes, you propose and the owner approves.

**Characters (rigged cut-outs):**
- **Tallow, the wanderer.**
  - The redesign with the staff, and the lantern on its chain as separate parts so it can swing.
  - Parts must allow: run, jump, double jump, wall cling, dash, glide, the staff swing forward, up and down (and the pogo), the charged swing, the lantern throw (the lantern flung out on its chain), the light slam, the flare, being hurt, and resting at a shrine.
  - **(ask)** His outfit, and whether he needs any other view than side-on.
- **The guardian:** a father-like, aged trainer Lamplighter, the demo's boss in The Old Lamp (room 13). He fights in one escalating fight and gives Tallow his wick, Mentor's Flame. **(ask)** His look, his weapon or lantern, and the motions his attacks need.
- **The paper-craft peddler:** the merchant, a folded-paper creature with a pack of goods who mimes haggling, in Wickhollow. **(ask)** His look.
- **The fellow Lamplighter:** at Wickhollow only; mimes hints and lore. **(ask)** Their look.
- **The forest folk:** small paper creatures of the Dusk Wood living their routines (through Living Minds). **(ask)** How many kinds, and what they are.
- **Lumen, Tallow's sister,** and **Ashen, the rogue Void agent:** seen on the narrated pages, and Ashen glimpsed in play (a shadow passing, a torn page). **(ask)** Their looks, and whether either needs a rig or only page art.

**Creatures (rigged cut-outs; design document, "Creatures, boss and finale"):**

| Creature | Chapter | What it does | What its parts must allow |
| --- | --- | --- | --- |
| Thorn-beetle | Dusk Wood | Patrols a ledge; touching it hurts (exists) | Patrol, turn; stunned (it tips and trembles in code now) |
| Paper moths | Dusk Wood | Flutter toward the lantern; scattered by the flare, knocked down by the swing | Flight, scatter, knocked down |
| Inkcap toads | Dusk Wood | Mushroom-capped toads that hop and spit ink blots; the flare makes them shrink into their caps | Hop, spit, shrink into the cap; the ink blot projectile |
| Root crawlers | Roots Below | Pale centipede-like roots that crawl on walls and ceilings; they recoil from light | Crawl on floor, wall and ceiling; recoil |
| Spore puffers | Roots Below | Fungi that burst into choking spore clouds; the flare burns the spores away | Rest, swell, burst |
| Shade wisps | Roots Below | Void-flecked shadows that flicker toward the wanderer and drain oil on touch | Drift, flicker, touch |

Two notes on the creatures:
- **Void-touched creatures** in the Roots Below are freed when defeated: the darkness lifts off them in wisps and they flutter or scurry away, leaving embers and oil. **(ask)** Whether "Void-touched" changes their art (a dark overlay in code, or painted variants).
- **(ask)** Each creature's anatomy and size.

**Environments,** chapter by chapter. Rooms are on the design document's room table. Room layouts are not designed yet: the builder proposes each room, and the owner approves it (round 19). **Set pieces depend on layouts, so ask whether this session proposes the room layouts first or waits for them.**
- **Chapter 1, the Dusk Wood** (rooms 1 to 8):
  1. Meadow Gate
  2. Beetle Mound
  3. Mushroom Hollow
  4. Paper Bridge
  5. **Wickhollow,** the settlement: a village of paper houses built around old candle-stubs, with the peddler's stall
  6. Canopy Climb (vertical)
  7. Hollow Trunk (a shaft)
  8. Crown and Shrine

  The bar test's dusk-forest pieces cover part of it. **(ask)** What each room needs beyond them: canopy branches, the trunk's inside, the crown.
- **Chapter 2, the Roots Below** (rooms 9 to 13), eerier:
  9. Root Cavern
  10. Fungus Gallery
  11. Updraft Well (spore updrafts)
  12. Paper Falls (with a shrine)
  13. **The Old Lamp:** the guardian's home around a great old lamp

  Everything here is new: caverns of roots, glowing fungi, paper falls, cave walls, ceilings and floors. **(ask)** Each room's look.
- **For each chapter:** sky or ceiling, far, distant, mid and near cards; ground strips; ledges, walls, ceilings and slopes.
  - Locks need a ceiling over them (the Nov 17 sequence break).
  - Slopes are walkable to 30°.
  - **(ask)** The tile and slope art approach: painted strips like the bar test, or pieces fitted to the engine's slope tiles and ground lines.

**Gameplay pieces and props:**
- **Paper folds:** steps that stand up, bridges that swing down, platforms. Today they are drawn in code as placeholders (`src/paper.rs`). **(ask)** How many kinds.
- **Light-sealed doors and their gold seals;** the door opens like a page.
- **Thin paper walls** the dash breaks, and their torn pieces.
- **Shrines,** a Lamplighter's lamp the wanderer relights: unlit and lit.
- **Six lamp memories:** small unlit lamps hidden in rooms, each giving a glass fragment when lit; unlit and lit.
- **Lost pages,** the pickups that give powers and specials: **(ask)** their pickup look.
- **Pickups:** glass fragments, oil vessels, oil pickups, health pickups, embers (the currency), staff upgrades, and the dropped oil and embers left where Tallow fell.
- **The four wicks:** Slow Burn, Ember Wick, Wide Flare, Mentor's Flame. They need icons, and an object if found in the world.
- **Spore updraft vents** (room 11).
- **Hazards:** **(ask)** thorns, ink pools or others, per the room layouts.

**Pages (the storybook moments):**
- **The opening narrated page:** the two Lamplighter siblings at dusk, Ashen tearing Lumen away, her lantern dimming. It folds down into room 1.
- **The ending narrated page and its tease:** after the guardian, Lumen's fading lantern and Ashen shown, "showing there is more to come."
- **The pictured pages,** one per power and special, each the lost page that gives it, showing the move and its button with no words:
  - paper power, double jump, wall jump, dash, glide;
  - charged swing, lantern throw, light slam.

  **(ask)** Whether the flare gets one (it is known from the start), and how button glyphs are drawn, since they change with keyboard or pad.
- **The page turn:** a real page curl about 1.5 s long. **(ask)** Whether it needs painted art (the page's back, the next spread) or is drawn in code.
- **The lost pages album:** the pages shown in the pause screen.

**Interface** (paper-cut and minimal):
- **HUD:** glass masks for health, the oil gauge in a little lantern icon, the ember count; it hides when idle.
- **Pause:** resume, return to title and quit; inventory and wicks (wick slots, upgrades, embers); settings (volume, display, controls with rebinding; the demo is English only); the lost pages album.
- **(ask)** A title screen, a logo, a cursor, button prompts, and fonts. Fonts are not made by the image model; ask where they come from.

**Not in this prompt unless the owner says:** music and sound (the design document decides the music's style, but this prompt is about pictures; ask once whether audio is wanted here), and anything for the full game.

## 7. What you hand over

1. **The manifest,** `art/manifest.toml`. Ask the owner to approve its fields before filling it. One entry per asset:
   - its id and class;
   - what it is for (design document section and room);
   - its master files;
   - its rig (for characters);
   - its intended on-screen size in world units;
   - its layer or depth card;
   - its pivot or anchor;
   - its states (unlit or lit, closed or open);
   - its status (planned, generating, kept, rigged, filled, accepted).

   Known sizes to fit, at 1080p:
   - the wanderer's box is 56 by 120 and his rig is drawn at 0.14 of its master;
   - the beetle is about 150 long at 0.16;
   - the bar test's cards stand at depths of 2500, 1500, 800 and 350 behind or in front of the playfield (`src/vignette.rs`);
   - the camera is 1500 in front.

   Ask for sizes the design doesn't give.
2. **Every asset kept, logged and passing** `cargo xtask asset-check` and, at the end, `cargo xtask asset-ship-check`.
3. **A contact sheet per batch,** opened for the owner in Chrome, with the critics' results.
4. **In-scene proofs.** Before an asset is called accepted, see it in the game's own renderer with the paper look on. Put it beside the bar test's art at its real size and depth, and check where it meets its neighbours: rims, overlaps, ground lines. Rig characters in motion, not only at rest.
   - Use lanternfold's shots binary if it can show it. If not, ask how the owner wants it previewed; don't change game code unasked.
   - **Before an acceptance pass, check the GPU is free** and make the renders real.
5. **A review:** when a chapter's art is complete, an independent agent reviews it against the quality bar and the bar test's look, given the stills and not your conclusions. Then the owner signs it off.
6. **A short progress note** in `docs/plan.md` and a decision row for every answer.

## 8. Order of work

1. **Read everything in section 2.** Check section 5 against the folder and report any difference.
2. **Ask your first round** (two to four questions at a time):
   - confirm the rule against painting paper rims and shadows;
   - who picks each kind of asset;
   - whether this session proposes room layouts;
   - Tallow's starting point;
   - whether audio is in scope.
3. **Draft the manifest** and get it approved.
4. **Lock the style on a test batch:** two or three new subjects (one creature, one prop, one Roots Below backdrop piece) beside the bar test's art in the renderer. Get the owner's word that they match before going wide.
5. **Generate in this order:** characters and creatures (they take longest: pick, rig, cut, fill), then props, pickups and interface, then pages, then room environments once layouts are approved.
6. **Chapter by chapter:** proofs in scene, the review, the owner's sign-off.
7. **Run the ship gate** and finish the manifest.

When something isn't covered here or in the design document, ask. Don't guess.
