# lanternfold: Spec

The pop-up storybook metroidvania that shows off AgenticEngine: a tech demo, one fleshed-out first area. It grows from the engine's bar test (`../AgenticEngine/docs/design/bar-test.md`), whose world, wanderer, creatures and look the owner loves: "the whimsical pop up style with Ori whimsy" (`DECISIONS.md`, Nov 16).

**The design document (Nov 17):** the Claude Doc "lanternfold: Design Document" (https://claude.ai/artifact/Hxea9cmiF3i3PLEy3N5Hs5) holds the whole design: the tech demo's requirements first, then the full game. It was built in the design session of Nov 17, and that session's answers (`DECISIONS.md`, Nov 17, "The design session", rounds 1 to 32) change parts of this spec: the boss is now the guardian, not the paper moth; the forest giant is removed from the demo; room 13 is The Old Lamp and room 14 is removed (13 rooms); room 5 is the settlement Wickhollow; powers and specials are found as lost pages; the six secrets are lamp memories; combat adds the staff and lantern oil; the bar test's three lives become masks. Where this spec and the design document differ, the design document and the dated decisions win.

## Concept (Decided Nov 16, 2026)

- **A tech demo for AgenticEngine:** a fleshed-out first level of a pop-up-style metroidvania, made through the engine's agent pipeline.
- **A full area:** about 10 to 12 rooms in one region, with a save point and a climax; about 15 to 20 minutes of play. (With five abilities to teach, the room count is Proposed below.)
- **The look:** the bar test's: a pop-up book at dusk, paper-cut pieces folding up into view, ink and watercolour, Ori's whimsy, deep layered parallax, glowing life.

## The wanderer's abilities (Decided Nov 16)

- **The lantern's paper power:** its light makes folded paper pop up into platforms and bridges, and opens light-sealed doors.
- **Movement: double jump, dash, wall jump and glide**, all four.
- **Taught gradually:** every movement is taught to the player gradually, and only movement already taught can overcome an obstacle (the owner's words). No obstacle may need a move the player hasn't been taught.
- **Combat: a lantern flare,** a short burst of light that stuns or drives creatures back; enemies are hazards to time and outwit.

## The lantern (Decided Nov 17)

- **The flare:** a tap burst, an instant ring of light about 260 across; creatures it reaches are stunned about 1.5 s and driven back. The lantern dims and refills over about 1.2 s: the cooldown shows on the lantern.
- **The paper power:** folded paper within the lantern's glow, about 300 around the wanderer, unfolds by itself into its platform or bridge and folds back about 1 s after the light leaves it.
- **Light-sealed doors:** a glowing paper seal; a flare that reaches it unfolds the door open for good.

## Rooms and climax (Decided Nov 16)

- **Both:** a continuous camera within a chapter of rooms, and a page turn between chapters.
- **The climax, both:** a new boss drawn to the lantern, then the forest giant carries the wanderer out.

## Repo (Decided Nov 16)

- Its own repo, `lanternfold`, a sibling of `../AgenticEngine`, with the engine as a path dependency (as harvest-1621 has it). **Local only** until the owner says.

## The area (Decided Nov 16)

- **The area's shape:** two chapters. **Chapter 1, the Dusk Wood** (the bar test's forest: meadow, mound, the giant's glade, the canopy), then a page turn into **chapter 2, the Roots Below** (caverns of roots, glowing fungi, paper falls), ending at the boss's hollow. About 14 rooms: five abilities need about two rooms each to teach (a safe room to learn it, a room that tests it) plus rooms that combine them.
- **The order abilities come in,** each found in its own room, then taught, then needed: the flare (from the start), the lantern's paper power, double jump, wall jump, dash, glide.

## Rooms, teaching, secrets, platforms (Decided Nov 16)

- **The rooms**, in order: (1) Meadow Gate, (2) Beetle Mound, (3) Mushroom Hollow, (4) Paper Bridge, (5) Giant's Glade, (6) Canopy Climb, (7) Hollow Trunk, (8) Crown and Shrine; a page turn; (9) Root Cavern, (10) Fungus Gallery, (11) Updraft Well, (12) Paper Falls, (13) Moth's Hollow, (14) Giant's Reach. What each holds: `DECISIONS.md`, Nov 16, "The rooms, teaching, secrets and platforms".
- **Teaching:** pictured pages: a small pop-up illustration unfolds when a power is found, showing the move and its button, with no words; the room then teaches by its shape.
- **Secrets:** six lost pages, each behind a power found later (where: `data/map.toml`); all six unfold a final illustration at the end.
- **Platforms:** native Windows first, keyboard and gamepad; the web later.

## Movement (Decided Nov 16)

- **Feel:** tight and precise, Hollow Knight-like.
- **Controls:** move on arrows, A and D, the left stick or the d-pad; jump on Space, W or Up, or the south button (in the air, a double jump; on a wall, a wall jump; held in the air, a glide); dash on Shift or X, RB/R1; flare on F or C, the west button.
- **Wall jump:** cling and slide; jump leaps up and away.
- **Dash:** horizontal along the facing, breaking thin paper walls; once in the air until landing or touching a wall.
- **The ground:** slopes, made in the engine (AgenticEngine's `DECISIONS.md`, Nov 16, "Track G, M8: slopes").

## Proposed (each needs the owner's answer)

- **The teaching rule, checked:** each room's data lists the moves it needs; a test walks the map in the order the player can and fails if any obstacle needs a move not yet taught.
- **The boss:** a great paper moth drawn to the lantern, fought with flare timing and the new moves.
- **The finale:** the roots give way as the moth falls; the forest giant reaches down and carries the wanderer up into the dawn.

## Open

- The save shrine's form and what it saves; a map screen.
- New creatures beyond the thorn-beetle; the boss's design.
- Story beats and any words on screen.
- Music and sound per chapter.
- How the review's notes on the bar test (pieces rendered at different detail and ink weight; the small items) shape the style guide.
