//! The lantern (`docs/plan.md`, step 4; `SPEC.md`, "The lantern"; `DECISIONS.md`, Nov 17): the
//! flare, a tap burst of light on a cooldown that stuns what it reaches and drives it back; the
//! paper power, folded paper that unfolds where the lantern's glow reaches and folds back a moment
//! after it leaves; and light-sealed doors, opened for good by a flare that reaches the seal. Its
//! numbers are `data/lantern.toml`. Only state and rules here; the vignette draws them, and reads
//! what the glow and a flare reach from their drawn light (the engine's track O step 3).

use engine_agent::doc::{self, Item};

/// The tuning, built in.
/// The tuning, built in: `tuning/lantern` in [`crate::data`].
pub fn tuning_text() -> &'static str {
    crate::data::text("tuning/lantern")
}

/// The lantern's numbers (see `data/lantern.toml` for what each is).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub flare_radius: f64,
    pub stun: f64,
    pub push: f64,
    pub push_drag: f64,
    pub cooldown: f64,
    pub glow_radius: f64,
    pub unfold_time: f64,
    pub fold_delay: f64,
    pub fold_time: f64,
    pub door_time: f64,
}

/// The built-in tuning.
pub fn tuning() -> Tuning {
    read_tuning(tuning_text()).expect("data/lantern.toml reads")
}

/// Reads a tuning from its TOML.
pub fn read_tuning(text: &str) -> Result<Tuning, String> {
    let root = doc::parse(text).map_err(|e| format!("lantern: {e}"))?;
    let f = |key: &str| -> Result<f64, String> {
        match root.get(key).map(|e| &e.item) {
            Some(Item::Float(v)) => Ok(*v),
            Some(Item::Int(v)) => Ok(*v as f64),
            Some(_) => Err(format!("lantern: {key} must be a number")),
            None => Err(format!("lantern: missing {key}")),
        }
    };
    Ok(Tuning {
        flare_radius: f("flare_radius")?,
        stun: f("stun")?,
        push: f("push")?,
        push_drag: f("push_drag")?,
        cooldown: f("cooldown")?,
        glow_radius: f("glow_radius")?,
        unfold_time: f("unfold_time")?,
        fold_delay: f("fold_delay")?,
        fold_time: f("fold_time")?,
        door_time: f("door_time")?,
    })
}

/// A box: top-left and size, in world units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    /// How far `p` is from the box (0 inside).
    pub fn distance(&self, p: (f64, f64)) -> f64 {
        let dx = (self.x - p.0).max(p.0 - (self.x + self.w)).max(0.0);
        let dy = (self.y - p.1).max(p.1 - (self.y + self.h)).max(0.0);
        engine_core::math::sqrt(dx * dx + dy * dy)
    }

    /// Whether the two boxes overlap (touching edges don't).
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

/// The lantern's flare: how full it is (1 ready, 0 just spent) and seconds since the last flare.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lantern {
    pub charge: f64,
    pub since: Option<f64>,
}

impl Default for Lantern {
    fn default() -> Self {
        Lantern {
            charge: 1.0,
            since: None,
        }
    }
}

impl Lantern {
    pub fn ready(&self) -> bool {
        self.charge >= 1.0
    }

    /// A press of the flare: spends the charge if it is full; whether it flared.
    pub fn flare(&mut self) -> bool {
        if !self.ready() {
            return false;
        }
        self.charge = 0.0;
        self.since = Some(0.0);
        true
    }

    /// Refills over the cooldown; whether it came full this step (for the lantern's little
    /// "ready" glint).
    pub fn step(&mut self, t: &Tuning, dt: f64) -> bool {
        if let Some(s) = &mut self.since {
            *s += dt;
        }
        let was = self.charge;
        self.charge = (self.charge + dt / t.cooldown).min(1.0);
        was < 1.0 && self.charge >= 1.0
    }
}

/// How a piece of folded paper unfolds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Stands up from the ground it is hinged on, its base at the box's bottom.
    Step,
    /// Stands upright at one end, the hinge, and swings down flat into a bridge: `1.0` hinged at
    /// its left end, `-1.0` at its right.
    Bridge(i8),
}

/// A piece of folded paper: its box once unfolded, how it unfolds, how far up it is (0 folded, 1
/// unfolded), and seconds since the light last reached it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fold {
    pub rect: Rect,
    pub kind: Kind,
    pub up: f64,
    pub dark: f64,
}

/// What a fold did this step, for its sound and paper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folding {
    Still,
    /// It began to unfold, or came fully up.
    Unfolding,
    Opened,
    /// It began to fold back.
    Closing,
}

impl Fold {
    pub fn new(rect: Rect, kind: Kind) -> Fold {
        Fold {
            rect,
            kind,
            up: 0.0,
            dark: f64::INFINITY,
        }
    }

    /// One step, `lit` if the glow reaches it and the paper power is learned.
    pub fn step(&mut self, t: &Tuning, lit: bool, dt: f64) -> Folding {
        let was = self.up;
        let was_dark = self.dark;
        if lit {
            self.dark = 0.0;
            self.up = (self.up + dt / t.unfold_time).min(1.0);
        } else {
            self.dark += dt;
            if self.dark >= t.fold_delay {
                self.up = (self.up - dt / t.fold_time).max(0.0);
            }
        }
        if was == 0.0 && self.up > 0.0 {
            Folding::Unfolding
        } else if was < 1.0 && self.up >= 1.0 {
            Folding::Opened
        } else if was == 1.0 && self.up < 1.0 && was_dark < t.fold_delay {
            Folding::Closing
        } else {
            Folding::Still
        }
    }

    /// Whether it is about to fold back (in the last half of its wait out of the light): it
    /// trembles.
    pub fn trembling(&self, t: &Tuning) -> bool {
        self.up >= 1.0 && self.dark >= t.fold_delay * 0.5 && self.dark < t.fold_delay
    }

    /// Its drawn piece (AgenticEngine track F step 1): a step stands up from its foot, a bridge
    /// swings down about its hinge, each springing past (the engine's `Curve::POP`) and trembling.
    pub fn piece(&self) -> engine_popup::Piece {
        let r = self.rect;
        let motion = match self.kind {
            Kind::Step => engine_popup::Motion::Stand,
            Kind::Bridge(side) => engine_popup::Motion::Swing(side),
        };
        engine_popup::Piece::new((r.x, r.y, r.w, r.h), motion, engine_popup::Curve::POP).trembles()
    }

    /// Whether it bears weight: fully unfolded.
    pub fn solid(&self) -> bool {
        self.up >= 1.0
    }
}

/// A light-sealed door: its box, the seal on it, and how far open it is (0 shut, 1 open), once
/// flared.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub rect: Rect,
    pub seal: (f64, f64),
    pub open: f64,
    pub opening: bool,
}

impl Door {
    pub fn new(rect: Rect, seal: (f64, f64)) -> Door {
        Door {
            rect,
            seal,
            open: 0.0,
            opening: false,
        }
    }

    /// A flare: opens the door if it `reached` the seal (the flash's drawn light on the seal, read
    /// by the game: the engine's track O step 3); whether it began to open.
    pub fn flared(&mut self, reached: bool) -> bool {
        if self.opening || !reached {
            return false;
        }
        self.opening = true;
        true
    }

    pub fn step(&mut self, t: &Tuning, dt: f64) {
        if self.opening {
            self.open = (self.open + dt / t.door_time).min(1.0);
        }
    }

    /// Its drawn piece (AgenticEngine track F step 1): a page hinged at its left edge, eased open.
    pub fn piece(&self) -> engine_popup::Piece {
        let r = self.rect;
        engine_popup::Piece::new(
            (r.x, r.y, r.w, r.h),
            engine_popup::Motion::Page,
            engine_popup::Curve::Smooth,
        )
    }

    /// Whether it still blocks the way.
    pub fn solid(&self) -> bool {
        self.open < 0.5
    }
}

/// The seal's radius: a flare reaching its edge opens it.
pub const SEAL_RADIUS: f64 = 24.0;
