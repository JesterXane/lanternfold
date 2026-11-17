//! The lantern (`src/lantern.rs`; `SPEC.md`, "The lantern"): the flare's cooldown and reach, a
//! creature's stun, the paper unfolding in the light and folding back out of it, and a sealed door
//! opened for good by a flare.

use lanternfold::lantern::{Door, Fold, Folding, Kind, Lantern, Rect, Stun, tuning};

const DT: f64 = 1.0 / 60.0;

#[test]
fn a_flare_spends_the_lantern_until_it_refills() {
    let t = tuning();
    let mut lamp = Lantern::default();
    assert!(lamp.flare());
    assert!(!lamp.flare(), "a second flare before the refill");
    let mut came_full = false;
    let steps = (t.cooldown / DT).ceil() as usize + 1;
    for _ in 0..steps {
        came_full |= lamp.step(&t, DT);
    }
    assert!(came_full && lamp.ready());
    assert!(lamp.flare());
}

#[test]
fn a_flare_reaches_only_so_far() {
    let t = tuning();
    let near = Rect::new(t.flare_radius - 10.0, 0.0, 50.0, 50.0);
    let far = Rect::new(t.flare_radius + 10.0, 0.0, 50.0, 50.0);
    assert!(Lantern::reaches(&t, (0.0, 10.0), &near));
    assert!(!Lantern::reaches(&t, (0.0, 10.0), &far));
}

#[test]
fn a_stun_drives_the_creature_away_and_wears_off() {
    let t = tuning();
    let mut stun = Stun::default();
    stun.strike(&t, 0.0, 100.0);
    let mut moved = 0.0;
    let steps = (t.stun / DT).ceil() as usize + 2;
    for _ in 0..steps {
        moved += stun.step(&t, DT);
    }
    assert!(moved > 0.0, "driven away from the light");
    assert!(!stun.stunned());
}

#[test]
fn paper_unfolds_in_the_light_and_folds_back_after_a_wait() {
    let t = tuning();
    let mut fold = Fold::new(Rect::new(0.0, 0.0, 100.0, 100.0), Kind::Step);
    assert!(fold.lit(&t, (100.0 + t.glow_radius - 1.0, 50.0)));
    assert!(!fold.lit(&t, (100.0 + t.glow_radius + 1.0, 50.0)));
    let mut opened = false;
    for _ in 0..((t.unfold_time / DT).ceil() as usize + 1) {
        opened |= fold.step(&t, true, DT) == Folding::Opened;
    }
    assert!(opened && fold.solid());
    // Still up through the wait out of the light, then folding.
    for _ in 0..((t.fold_delay / DT) as usize - 1) {
        fold.step(&t, false, DT);
    }
    assert!(fold.solid(), "folded before its wait was out");
    for _ in 0..((t.fold_time / DT).ceil() as usize + 3) {
        fold.step(&t, false, DT);
    }
    assert!(!fold.solid() && fold.up == 0.0);
}

#[test]
fn a_flare_at_the_seal_opens_the_door_for_good() {
    let t = tuning();
    let mut door = Door::new(Rect::new(0.0, 0.0, 70.0, 300.0), (35.0, 200.0));
    assert!(!door.flared(&t, (35.0 + t.flare_radius + 60.0, 200.0)));
    assert!(door.flared(&t, (35.0 - 60.0, 210.0)));
    for _ in 0..((t.door_time / DT).ceil() as usize + 1) {
        door.step(&t, DT);
    }
    assert!(!door.solid() && door.open == 1.0);
}
