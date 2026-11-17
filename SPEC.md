# lanternfold: Spec

The pop-up storybook metroidvania that shows off AgenticEngine: a tech demo, one fleshed-out first area. It grows from the engine's bar test (`../AgenticEngine/docs/design/bar-test.md`), whose world, wanderer, creatures and look the owner loves: "the whimsical pop up style with Ori whimsy" (`DECISIONS.md`, Nov 16).

## Concept (Decided Nov 16, 2026)

- **A tech demo for AgenticEngine:** a fleshed-out first level of a pop-up-style metroidvania, made through the engine's agent pipeline.
- **A full area:** about 10 to 12 rooms in one region, with a save point and a climax; about 15 to 20 minutes of play. (With five abilities to teach, the room count is Proposed below.)
- **The look:** the bar test's: a pop-up book at dusk, paper-cut pieces folding up into view, ink and watercolour, Ori's whimsy, deep layered parallax, glowing life.

## The wanderer's abilities (Decided Nov 16)

- **The lantern's paper power:** its light makes folded paper pop up into platforms and bridges, and opens light-sealed doors.
- **Movement: double jump, dash, wall jump and glide**, all four.
- **Taught gradually:** every movement is taught to the player gradually, and only movement already taught can overcome an obstacle (the owner's words). No obstacle may need a move the player hasn't been taught.
- **Combat: a lantern flare,** a short burst of light that stuns or drives creatures back; enemies are hazards to time and outwit.

## Rooms and climax (Decided Nov 16)

- **Both:** a continuous camera within a chapter of rooms, and a page turn between chapters.
- **The climax, both:** a new boss drawn to the lantern, then the forest giant carries the wanderer out.

## Repo (Decided Nov 16)

- Its own repo, `lanternfold`, a sibling of `../AgenticEngine`, with the engine as a path dependency (as harvest-1621 has it). **Local only** until the owner says.

## The area (Decided Nov 16)

- **The area's shape:** two chapters. **Chapter 1, the Dusk Wood** (the bar test's forest: meadow, mound, the giant's glade, the canopy), then a page turn into **chapter 2, the Roots Below** (caverns of roots, glowing fungi, paper falls), ending at the boss's hollow. About 14 rooms: five abilities need about two rooms each to teach (a safe room to learn it, a room that tests it) plus rooms that combine them.
- **The order abilities come in,** each found in its own room, then taught, then needed: the flare (from the start), the lantern's paper power, double jump, wall jump, dash, glide.

## Proposed (each needs the owner's answer)

- **The teaching rule, checked:** each room's data lists the moves it needs; a test walks the map in the order the player can and fails if any obstacle needs a move not yet taught.
- **The boss:** a great paper moth drawn to the lantern, fought with flare timing and the new moves.
- **The finale:** the roots give way as the moth falls; the forest giant reaches down and carries the wanderer up into the dawn.

## Open

- Platforms (native only, or the web too) and controls (keyboard, gamepad).
- The save point's form and what it saves; a map screen.
- New creatures beyond the thorn-beetle; the boss's design.
- Story beats and any words on screen.
- Music and sound per chapter.
- How the review's notes on the bar test (pieces rendered at different detail and ink weight; the small items) shape the style guide.
