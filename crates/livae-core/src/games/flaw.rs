//! Flaw: one sheet with one thing wrong in it: a contract, a set of claims, a table, a chart or a screen. Pick the
//! part, then say how sure you are; that second press locks the answer.

use super::packs::flaw::ITEMS;
use super::sharp::Answer;

/// What lies on the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sheet {
    /// Numbered lines of text under a heading (left and right): a contract, or claims to check.
    Text { head: (&'static str, &'static str), lines: &'static [(&'static str, &'static str)] },
    /// A label and a figure per row; a `sum` row has a line over it.
    Table { head: (&'static str, &'static str), rows: &'static [Row] },
    Chart(Chart),
    /// A small screen, part by part.
    Screen(&'static [Part]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub label: &'static str,
    pub value: &'static str,
    pub sum: bool,
}

/// Bars over an axis. The parts are the title, the axis, each bar, and the line under the chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chart {
    pub title: &'static str,
    /// The axis labels, evenly spaced from the bottom up.
    pub axis: &'static [&'static str],
    /// Each bar's name, its figure, and its height as a share of the axis.
    pub bars: &'static [(&'static str, &'static str, f32)],
    pub foot: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Title,
    Text,
    Label,
    Field,
    Action,
    Quiet,
    /// A check box with its words, ticked or not.
    Check(bool),
    /// A name on the left and a figure on the right, parted by a "|" in the text.
    Line,
}

/// A part of a screen: where it lies in the sheet (504 x 294), and what it says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub look: Look,
    pub at: (f32, f32, f32, f32),
    pub text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub q: &'static str,
    pub sheet: Sheet,
    /// The part that is wrong.
    pub flaw: usize,
    /// What is wrong, then what it means or how to mend it.
    pub why: (&'static str, &'static str),
}

impl Item {
    /// How many parts can be picked.
    pub fn parts(&self) -> usize {
        match self.sheet {
            Sheet::Text { lines, .. } => lines.len(),
            Sheet::Table { rows, .. } => rows.len(),
            Sheet::Chart(c) => c.bars.len() + 3,
            Sheet::Screen(parts) => parts.len(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Flaw {
    item: &'static Item,
    picked: Option<usize>,
    answer: Option<Answer>,
}

impl Flaw {
    pub fn count() -> usize {
        ITEMS.len()
    }

    pub fn new(at: usize) -> Self {
        Self { item: &ITEMS[at], picked: None, answer: None }
    }

    pub fn item(&self) -> &'static Item {
        self.item
    }

    pub fn picked(&self) -> Option<usize> {
        self.picked
    }

    pub fn answer(&self) -> Option<Answer> {
        self.answer
    }

    /// Pick a part; it can change until the confidence is staked.
    pub fn pick(&mut self, part: usize) -> bool {
        let ok = self.answer.is_none() && part < self.item.parts();
        if ok {
            self.picked = Some(part);
        }
        ok
    }

    /// Stake a confidence on the picked part: the answer is locked.
    pub fn stake(&mut self, level: usize) -> bool {
        let Some(picked) = self.picked.filter(|_| self.answer.is_none()) else { return false };
        self.answer = Some(Answer::staked(picked == self.item.flaw, level, 1.0));
        true
    }

    pub fn time_up(&mut self) {
        self.answer.get_or_insert(Answer::LATE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_pack_is_sound() {
        assert!(ITEMS.len() >= 45, "{} items", ITEMS.len());
        assert_eq!(ITEMS.iter().map(|i| i.why.0).collect::<HashSet<_>>().len(), ITEMS.len(), "a lesson is used twice");
        let count = |f: fn(&Sheet) -> bool| ITEMS.iter().filter(|i| f(&i.sheet)).count();
        assert!(count(|s| matches!(s, Sheet::Text { .. })) >= 18, "contracts and claims");
        assert!(count(|s| matches!(s, Sheet::Table { .. })) >= 12, "tables");
        assert!(count(|s| matches!(s, Sheet::Chart(_))) >= 7, "charts");
        assert!(count(|s| matches!(s, Sheet::Screen(_))) >= 8, "screens");
        for i in ITEMS {
            let name = i.why.0;
            assert!((4..=9).contains(&i.parts()) && i.flaw < i.parts(), "{name}: part {} of {}", i.flaw, i.parts());
            assert!(i.q.ends_with('?') && i.why.0.ends_with(['.', '?']) && i.why.1.ends_with(['.', '?']), "{name}");
            if let Sheet::Chart(c) = i.sheet {
                assert!(c.axis.len() >= 2 && c.bars.iter().all(|b| b.2 > 0.0 && b.2 <= 1.0), "{name}");
            }
        }
        // The flaw is not always in the same place.
        let places: HashSet<usize> = ITEMS.iter().map(|i| i.flaw).collect();
        assert!(places.len() >= 5 && (0..9).all(|p| ITEMS.iter().filter(|i| i.flaw == p).count() * 5 <= ITEMS.len() * 2), "{places:?}");
    }

    #[test]
    fn a_part_is_picked_then_staked_on() {
        let mut g = Flaw::new(0);
        let (right, wrong) = (g.item().flaw, (g.item().flaw + 1) % g.item().parts());
        assert!(!g.stake(1), "nothing is picked yet");
        assert!(!g.pick(99) && g.pick(wrong) && g.pick(right), "the pick can change");
        assert!(g.stake(1));
        assert_eq!(g.answer(), Some(Answer { ok: true, points: 60, sure: Some(80) }));
        assert!(!g.pick(wrong) && !g.stake(2));
        g.time_up();
        assert_eq!(g.answer().map(|a| a.points), Some(60), "an answer stays");

        let mut g = Flaw::new(0);
        g.pick(wrong);
        g.stake(2);
        assert_eq!(g.answer(), Some(Answer { ok: false, points: -130, sure: Some(95) }));
        let mut g = Flaw::new(0);
        g.pick(right);
        g.time_up();
        assert_eq!(g.answer(), Some(Answer::LATE), "a pick without a stake is no answer");
    }
}
