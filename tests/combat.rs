//! The beetle on the engine's combat kit (track H step 5; AgenticEngine `DECISIONS.md`,
//! 2026-11-18, "Track H step 5, lanternfold's beetle on the kit"): the thorn-beetle's and the
//! wanderer's combat files, and a second creature, test-only, that differs from the beetle only in
//! its data (`tests/data/sturdy_beetle.combat.toml`) on the same patrol and flare code.

use lanternfold::lantern::tuning;
use lanternfold::vignette::{
    Ctx, beetle_combat, build, combat_shapes, flare_hit, fresh_vitals, wanderer_combat,
};

const STURDY: &str = include_str!("data/sturdy_beetle.combat.toml");
const DT: f64 = 1.0 / 60.0;

#[test]
fn the_beetle_and_the_wanderer_read_their_files() {
    let beetle = combat_shapes(beetle_combat());
    let wanderer = combat_shapes(wanderer_combat());
    assert_eq!(
        fresh_vitals(&wanderer).health(),
        12,
        "three lanterns in quarters"
    );
    assert!(beetle.responses().harmless_while_stunned);
    let bite = beetle
        .pose(engine_core::transform::Affine::IDENTITY, |_| None, None)
        .unwrap()
        .into_iter()
        .find(|p| p.name == "thorns")
        .unwrap();
    let effect = bite.effect.unwrap();
    assert_eq!(
        (effect.damage, effect.impulse, effect.hitstop),
        (4, (0.0, 630.0), (0.25, 0.1)),
        "a lantern, the hurt hop and the hit-stop lanternfold had"
    );
}

/// The beetle with `file`'s data, flared from 100 to its left, and where its patrol and push take
/// it over `steps` steps; whether it was stunned.
fn flared(file: &str, steps: usize) -> (f64, bool) {
    let mut built = build(false);
    let mut tb = built.beetle;
    tb.combat = combat_shapes(file);
    tb.beetle.vitals = fresh_vitals(&tb.combat);
    let x0 = tb.beetle.x;
    tb.beetle
        .vitals
        .take_hit("flare", &flare_hit(&tuning()), x0 - 100.0, x0);
    let stunned = tb.beetle.vitals.stunned();
    let mut ctx = Ctx {
        stage: &mut built.stage,
        run: &mut built.run,
        heard: &mut built.heard,
        ground: &built.ground,
    };
    for _ in 0..steps {
        ctx.step_beetle(&mut tb, DT);
    }
    (tb.beetle.x - x0, stunned)
}

#[test]
fn a_second_creature_differs_from_the_beetle_only_in_its_data() {
    let (beetle_moved, beetle_stunned) = flared(beetle_combat(), 30);
    let (sturdy_moved, sturdy_stunned) = flared(STURDY, 30);
    assert!(beetle_stunned && !sturdy_stunned, "a flare doesn't stun it");
    assert!(
        beetle_moved > 20.0,
        "the beetle is driven away: {beetle_moved}"
    );
    assert!(
        sturdy_moved.abs() < beetle_moved,
        "the sturdy one only patrols on: {sturdy_moved}"
    );
    let sturdy = combat_shapes(STURDY);
    let bite = sturdy
        .pose(engine_core::transform::Affine::IDENTITY, |_| None, None)
        .unwrap()
        .into_iter()
        .find(|p| p.name == "thorns")
        .unwrap();
    let mut wanderer = fresh_vitals(&combat_shapes(wanderer_combat()));
    let out = wanderer
        .take_hit("thorns", &bite.effect.unwrap(), 0.0, 10.0)
        .unwrap();
    assert_eq!(
        (out.damage, wanderer.health()),
        (8, 4),
        "two lanterns a bite"
    );
    assert_eq!(fresh_vitals(&sturdy).health(), 8);
}
