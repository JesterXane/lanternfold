//! The bar test's vignette in a window (`docs/design/bar-test.md`, step 6): `cargo run -p
//! bar-test --bin bar-test-window --release`. Arrows or A/D move, Space, Up or W jumps.

fn main() {
    if let Err(error) = engine_host::run(lanternfold::vignette::VignetteGame::default()) {
        eprintln!("lanternfold: {error}");
        std::process::exit(1);
    }
}
