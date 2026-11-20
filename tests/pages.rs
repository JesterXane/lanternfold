//! The double jump's pictured page (AgenticEngine track L step 4; its `DECISIONS.md`, 2026-11-19,
//! "Track L step 4, lanternfold's first page"): the card painted in code; the wanderer's looping
//! double jump; the page open at the try-out's start and folded away by the first double jump; no
//! page outside the try-out.

use engine_platform::input::{ActionMap, InputEvent, Key};
use lanternfold::pages::{CARD_TEXELS, PEAK, card, double_jump_clip};
use lanternfold::vignette::{self, Action};
use lanternfold::world::Play;

#[test]
fn the_card_is_cream_paper_with_a_torn_inked_edge() {
    let image = card().unwrap();
    assert_eq!(image.size(), CARD_TEXELS);
    let (w, _) = CARD_TEXELS;
    let at = |x: u32, y: u32| {
        let i = ((y * w + x) * 4) as usize;
        image.rgba()[i..i + 4].to_vec()
    };
    assert_eq!(at(0, 0)[3], 0, "torn away at the corner");
    let middle = at(120, 90);
    assert!(middle[0] > 225 && middle[3] == 255, "cream: {middle:?}");
    // Along the middle row from the left: clear, then ink, then paper.
    let row: Vec<u8> = (0..12).map(|x| at(x, 90)[0]).collect();
    assert!(row.contains(&64), "an inked edge: {row:?}");
}

#[test]
fn the_clip_loops_a_double_jump_lowered_to_the_card() {
    let (length, clip) = double_jump_clip();
    let skeleton = lanternfold::figure::RIG.skeleton();
    let root = skeleton
        .bones()
        .iter()
        .position(|b| b.parent.is_none())
        .unwrap();
    let height = |t: f64| -clip.pose_at(&skeleton, t).local[root].translation.1;
    let ground = height(0.0);
    // Its ends match, so it loops without a jump.
    assert!((height(length - 1.0 / 60.0) - ground).abs() < 1.0);
    // It rises twice: in the air, its upward speed slows, then picks up again (the second jump).
    let samples: Vec<f64> = (0..(length * 60.0) as usize)
        .map(|i| height(i as f64 / 60.0) - ground)
        .collect();
    let top = samples.iter().cloned().fold(0.0, f64::max);
    assert!((top - PEAK).abs() < 40.0, "the top is about PEAK: {top}");
    let speed: Vec<f64> = samples.windows(2).map(|w| w[1] - w[0]).collect();
    let second = (1..speed.len())
        .any(|i| samples[i] > 1.0 && speed[i] > speed[i - 1] + 2.0 && speed[i - 1] > 0.0);
    assert!(second, "a second push upward in the air: {speed:?}");
}

/// Steps `game` with the map's frame `n` times.
fn steps(game: &mut Play, map: &mut ActionMap<Action>, n: usize) {
    for _ in 0..n {
        game.step(&map.take_step());
    }
}

fn press(map: &mut ActionMap<Action>, down: bool) {
    map.handle(if down {
        InputEvent::KeyDown {
            key: Key::Space,
            repeat: false,
        }
    } else {
        InputEvent::KeyUp { key: Key::Space }
    });
}

#[test]
fn the_page_opens_in_the_tryout_and_folds_away_after_a_double_jump() {
    let mut map: ActionMap<Action> = ActionMap::new();
    vignette::bind(&mut map);
    let mut game = Play::new(true);
    steps(&mut game, &mut map, 30);
    let open = |game: &Play| game.pages().page().unwrap().openness();
    assert_eq!(open(&game), 1.0, "unfolded at the start");
    // A single jump leaves it.
    press(&mut map, true);
    steps(&mut game, &mut map, 10);
    press(&mut map, false);
    steps(&mut game, &mut map, 60);
    assert_eq!(open(&game), 1.0, "a single jump leaves it open");
    // Jump, then jump again in the air: it folds away.
    press(&mut map, true);
    steps(&mut game, &mut map, 8);
    press(&mut map, false);
    steps(&mut game, &mut map, 8);
    press(&mut map, true);
    steps(&mut game, &mut map, 2);
    press(&mut map, false);
    steps(&mut game, &mut map, 30);
    assert_eq!(open(&game), 0.0, "folded away after the double jump");
}

#[test]
fn there_is_no_page_outside_the_tryout() {
    let mut map: ActionMap<Action> = ActionMap::new();
    vignette::bind(&mut map);
    let mut game = Play::new(false);
    steps(&mut game, &mut map, 5);
    assert!(game.pages().page().is_none());
}
