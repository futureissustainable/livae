//! Verdict: the same thing made twice, and one of them is stronger. Pick it, then name the reason in one press.

use super::packs::verdict::DUELS;
use super::sharp::Answer;
use super::view::Scene;
use super::Rng;

/// Points for the stronger side, and for the right reason on top.
pub const RIGHT: i32 = 40;
const REASON: i32 = 20;
/// One side's drawing, in its own points.
pub const ART: (f32, f32) = (246.0, 294.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Hierarchy,
    Contrast,
    Clarity,
    Proportion,
}

impl Reason {
    pub const ALL: [Reason; 4] = [Reason::Hierarchy, Reason::Contrast, Reason::Clarity, Reason::Proportion];

    pub fn title(self) -> &'static str {
        match self {
            Reason::Hierarchy => "Hierarchy",
            Reason::Contrast => "Contrast",
            Reason::Clarity => "Clarity",
            Reason::Proportion => "Proportion",
        }
    }
}

/// Both sides differ in one thing only: that is the reason.
#[derive(Clone, Copy, Debug)]
pub struct Duel {
    pub q: &'static str,
    pub reason: Reason,
    pub why: (&'static str, &'static str),
    /// Draws the stronger (true) or the weaker side into a scene of `ART`'s size.
    pub art: fn(&mut Scene, bool),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    at: usize,
    /// The side (0 left, 1 right) the stronger one is on.
    winner: usize,
    picked: Option<usize>,
    reason: Option<Reason>,
    answer: Option<Answer>,
}

impl Verdict {
    pub fn count() -> usize {
        DUELS.len()
    }

    pub fn new(at: usize, mut dice: Rng) -> Self {
        Self { at, winner: dice.below(2), picked: None, reason: None, answer: None }
    }

    pub fn duel(&self) -> &'static Duel {
        &DUELS[self.at]
    }

    pub fn winner(&self) -> usize {
        self.winner
    }

    pub fn picked(&self) -> Option<usize> {
        self.picked
    }

    pub fn reason(&self) -> Option<Reason> {
        self.reason
    }

    pub fn answer(&self) -> Option<Answer> {
        self.answer
    }

    /// Pick a side; it can change until a reason is given.
    pub fn pick(&mut self, side: usize) -> bool {
        let ok = self.answer.is_none() && side < 2;
        if ok {
            self.picked = Some(side);
        }
        ok
    }

    /// Say why: the answer is locked.
    pub fn say(&mut self, reason: Reason) -> bool {
        if self.answer.is_some() || self.picked.is_none() {
            return false;
        }
        self.reason = Some(reason);
        self.lock();
        true
    }

    fn lock(&mut self) {
        let ok = self.picked == Some(self.winner);
        let points = if !ok { 0 } else if self.reason == Some(self.duel().reason) { RIGHT + REASON } else { RIGHT };
        self.answer = Some(Answer { ok, points, sure: None });
    }

    /// A side picked in time counts without its reason.
    pub fn time_up(&mut self) {
        if self.answer.is_none() {
            self.lock();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_pack_is_sound() {
        assert!(DUELS.len() >= 36, "{} duels", DUELS.len());
        assert_eq!(DUELS.iter().map(|d| d.why.0).collect::<HashSet<_>>().len(), DUELS.len(), "a lesson is used twice");
        for r in Reason::ALL {
            let n = DUELS.iter().filter(|d| d.reason == r).count();
            assert!(n >= 8 && n * 5 <= DUELS.len() * 2, "{r:?}: {n} of {}", DUELS.len());
        }
        for d in DUELS {
            let name = d.why.0;
            assert!(d.q.ends_with('?') && d.why.0.ends_with('.') && d.why.1.ends_with(['.', '?']), "{name}");
            let side = |strong| {
                let mut s = Scene::new(ART.0, ART.1);
                (d.art)(&mut s, strong);
                s
            };
            assert!(side(true) != side(false) && side(true) == side(true), "{name}: the sides must differ");
            assert!(side(true).hits.is_empty() && !side(false).items.is_empty(), "{name}");
        }
    }

    #[test]
    fn the_stronger_side_pays_and_its_reason_pays_more() {
        let play = |right: bool, reason: Option<Reason>| {
            let mut g = Verdict::new(0, Rng::new(7));
            assert!(!g.say(Reason::Clarity), "a side comes first");
            let side = if right { g.winner() } else { 1 - g.winner() };
            assert!(g.pick(1 - side) && g.pick(side) && !g.pick(2));
            match reason {
                Some(r) => assert!(g.say(r) && !g.say(r) && !g.pick(side)),
                None => g.time_up(),
            }
            g.answer().map(|a| (a.ok, a.points, a.sure)).unwrap()
        };
        let real = DUELS[0].reason;
        let other = Reason::ALL.into_iter().find(|r| *r != real);
        assert_eq!((play(true, Some(real)), play(true, other), play(true, None), play(false, Some(real))), ((true, 60, None), (true, 40, None), (true, 40, None), (false, 0, None)));
        let mut g = Verdict::new(0, Rng::new(7));
        g.time_up();
        assert_eq!(g.answer().map(|a| (a.ok, a.points)), Some((false, 0)));
        // Which side is stronger is dealt, not fixed.
        assert_eq!((0..20).map(|n| Verdict::new(0, Rng::new(n)).winner()).collect::<HashSet<_>>().len(), 2);
    }
}
