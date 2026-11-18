//! The lantern's reach read from its drawn light (the engine's track O step 3; `DECISIONS.md`,
//! 2026-11-17, "The engine's track O step 3" and "the flare's own threshold"): the folds unfold
//! where the lantern's own light on them is at least a threshold matched to `glow_radius` at full
//! charge, and a flare reaches what the peak flash's light lights at least as brightly as it
//! lights `flare_radius`.

use engine_render::light::{Light, PointLight};
use engine_render::probe::{LightArea, LightProbe};
use engine_render::scene::{NodeId, Pass, Rect, Scene, Visual};
use engine_render::transform::Transform;
use lanternfold::lantern::{Lantern, tuning};
use lanternfold::vignette::{
    VIEW, drawn_lantern, flare_threshold, glow_threshold, groups, lantern_share, seal_point,
};

/// The playfield's layers: the lantern's light (the wanderer's) and the folds'.
const LIGHT_LAYER: i32 = 40;
const FOLD_LAYER: i32 = 34;

fn lit_scene(light: PointLight, at: (f64, f64)) -> (Scene, NodeId) {
    let mut scene = Scene::default();
    let node = scene.add(
        Pass::World,
        None,
        LIGHT_LAYER,
        Visual::Light(Light::Point(light)),
        Transform::at(at.0, at.1),
    );
    (scene, node)
}

/// The lantern's own light on a 40-wide box `gap` to the right of it.
fn share_at(scene: &Scene, node: NodeId, gap: f64) -> f32 {
    let probe = LightProbe::new(&scene.frame(1.0, VIEW), &groups());
    let fold = Rect {
        x: gap,
        y: -10.0,
        width: 40.0,
        height: 20.0,
    };
    lantern_share(&probe.at(FOLD_LAYER, LightArea::Box(fold)), node)
}

#[test]
fn a_full_lantern_reaches_paper_as_far_as_the_glow_radius() {
    let t = tuning();
    let (scene, node) = lit_scene(drawn_lantern(0.0, &Lantern::default()), (0.0, 0.0));
    let threshold = glow_threshold(&t);
    assert!(share_at(&scene, node, t.glow_radius - 1.0) >= threshold);
    assert!(share_at(&scene, node, t.glow_radius + 1.0) < threshold);
}

#[test]
fn a_spent_lantern_reaches_less_far() {
    let t = tuning();
    let spent = Lantern {
        charge: 0.0,
        since: None,
    };
    let (scene, node) = lit_scene(drawn_lantern(0.0, &spent), (0.0, 0.0));
    assert!(share_at(&scene, node, t.glow_radius - 60.0) < glow_threshold(&t));
}

#[test]
fn the_peak_flash_reaches_as_far_as_the_flare_radius() {
    let t = tuning();
    let flared = Lantern {
        charge: 0.0,
        since: Some(0.0),
    };
    let (scene, node) = lit_scene(drawn_lantern(0.0, &flared), (0.0, 0.0));
    let threshold = flare_threshold(&t);
    assert!(share_at(&scene, node, t.flare_radius - 1.0) >= threshold);
    assert!(share_at(&scene, node, t.flare_radius + 1.0) < threshold);
}

#[test]
fn only_the_lanterns_light_counts() {
    let t = tuning();
    let (mut scene, lantern) = lit_scene(drawn_lantern(0.0, &Lantern::default()), (-2000.0, 0.0));
    // Another bright light right on the fold.
    scene.add(
        Pass::World,
        None,
        LIGHT_LAYER,
        Visual::Light(Light::Point(drawn_lantern(0.0, &Lantern::default()))),
        Transform::at(20.0, 0.0),
    );
    assert_eq!(share_at(&scene, lantern, 0.0), 0.0);
    assert!(glow_threshold(&t) > 0.0);
}

#[test]
fn a_seals_point_nearest_the_lantern_is_on_its_edge() {
    let (x, y) = seal_point((100.0, 50.0), (0.0, 50.0));
    assert!((x - (100.0 - lanternfold::lantern::SEAL_RADIUS)).abs() < 1e-9 && y == 50.0);
    assert_eq!(
        seal_point((100.0, 50.0), (105.0, 50.0)),
        (105.0, 50.0),
        "inside it"
    );
}
