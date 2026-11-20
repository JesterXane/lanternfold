# lanternfold: working rules

Working name for the pop-up storybook metroidvania, the tech demo that shows off AgenticEngine (`DECISIONS.md`, Nov 16). It grows from the engine's bar test (`../AgenticEngine/docs/design/bar-test.md`): the same world, wanderer and paper-cut look.

1. **Read `SPEC.md` first**, then `DECISIONS.md` and `docs/plan.md`, at the start of every session and before any change.
2. **Never make design decisions on your own.** If something isn't covered by `SPEC.md` and `DECISIONS.md`, or is marked **Proposed** or **Open**, ask the owner before building it. Don't guess, assume, or fill gaps. When the owner answers, record the decision in `DECISIONS.md` with the date.
3. **One change per request.** Do only what the request asks.
4. **No new dependency or build step without asking.** AgenticEngine is the dependency: a path dependency on `../AgenticEngine`, as harvest-1621 has it.
5. **No engine code in this repo.**
    - This repo holds game content, config, art, and the game-specific systems listed in `SPEC.md`.
    - Anything a second game could use unchanged belongs in AgenticEngine (`../AgenticEngine`).
    - Never modify the engine from a session in this repo. If the game needs an engine change, stop and ask.
6. **Tests:** write them with the code (TDD, as AgenticEngine's `CLAUDE.md` rule 5 sets out); run them only when the owner says. Never skip, weaken or delete a test to get a pass.
7. **Remote: https://github.com/JesterXane/lanternfold (private), since Nov 20** (`DECISIONS.md`). Commit after each step; push only when the owner says. Kept art is in Git LFS.
8. **Art through the pipeline.** Every picture and sound through AgenticEngine's M15 (recipes, contact sheets, provenance); reference frames from commercial games stay on the dev box and out of every repo.
9. **Keep instruction files short.** This file stays under 200 lines; detail goes in `docs/`.
