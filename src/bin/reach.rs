//! `cargo run --release --bin reach`: room 1's try-out ways proved by the engine's reachability
//! checker, with this game's own moves (the flare and the paper power), and its report printed
//! (AgenticEngine track D step 4; its `DECISIONS.md`, 2026-11-30, "Track D step 4, the reach
//! report"). Fails when the room has a problem.

use std::process::ExitCode;

fn main() -> ExitCode {
    let c = lanternfold::reach::room_check(
        &lanternfold::movement::tuning(),
        &lanternfold::reach::Tryout::new(),
    );
    print!("{}", engine_reach::report(&lanternfold::room::ROOM, &c));
    if c.problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
