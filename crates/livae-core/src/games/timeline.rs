//! Chrono: five milestones to put in order, earliest on top (drag a card, swap two, or move one step by step).
//! Locking the order shows the years: in place, one place off, or further. The day's five have years well apart, so the order is a matter of knowing, not of luck.

use chrono::NaiveDate;

use super::packs::timeline::EVENTS;
use super::{Rng, Topic};

pub const CARDS: usize = 5;
/// The day's five lie at least this many years apart.
pub const MIN_GAP: i32 = 8;

/// A milestone: what happened, where or by whom, its year (negative: BC), and why it still matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub title: &'static str,
    pub place: &'static str,
    pub year: i32,
    pub why: &'static str,
    pub topic: Topic,
}

/// "1928", or "2560 BC".
pub fn year_label(year: i32) -> String {
    if year < 0 { format!("{} BC", -year) } else { year.to_string() }
}

/// The five of `date`, in the mixed order the game starts with (never already sorted).
pub fn events(date: NaiveDate) -> [&'static Event; CARDS] {
    let mut rng = Rng::for_day(date, "chrono");
    let mut chosen: Vec<&'static Event> = Vec::with_capacity(CARDS);
    // Walk the pack in the day's order, keeping what lies far enough from everything kept so far; if the pack runs
    // out (it does not, a test deals years of days), the gap is halved.
    let mut gap = MIN_GAP;
    while chosen.len() < CARDS {
        for i in rng.order(EVENTS.len()) {
            let e = &EVENTS[i];
            if chosen.len() < CARDS && chosen.iter().all(|c| !std::ptr::eq(*c, e) && (c.year - e.year).abs() >= gap) {
                chosen.push(e);
            }
        }
        gap /= 2;
    }
    loop {
        rng.shuffle(&mut chosen);
        if !chosen.windows(2).all(|w| w[0].year <= w[1].year) {
            break;
        }
    }
    [chosen[0], chosen[1], chosen[2], chosen[3], chosen[4]]
}

/// How a card stands once the order is locked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Exact,
    /// One place off.
    Close,
    Off,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chrono {
    events: [&'static Event; CARDS],
    /// The player's order: `order[row]` is a card (a place in `events`).
    order: [usize; CARDS],
    /// The row picked for a swap or a move, until the order is locked.
    picked: Option<usize>,
    locked: bool,
    /// After the lock: show the true order instead of the player's.
    truth: bool,
    /// After the lock: the card whose "why it matters" shows.
    why: usize,
}

impl Chrono {
    pub fn new(date: NaiveDate) -> Self {
        Self::with(events(date))
    }

    pub fn with(events: [&'static Event; CARDS]) -> Self {
        Self { events, order: [0, 1, 2, 3, 4], picked: None, locked: false, truth: false, why: 0 }
    }

    pub fn event(&self, card: usize) -> &'static Event {
        self.events[card]
    }

    /// The cards row by row as shown: the player's order, or the true one when that is asked for after the lock.
    pub fn rows(&self) -> [usize; CARDS] {
        if self.locked && self.truth { self.sorted() } else { self.order }
    }

    /// The cards from the earliest to the latest.
    pub fn sorted(&self) -> [usize; CARDS] {
        let mut s = [0, 1, 2, 3, 4];
        s.sort_by_key(|c| self.events[*c].year);
        s
    }

    pub fn picked(&self) -> Option<usize> {
        self.picked
    }

    pub fn locked(&self) -> bool {
        self.locked
    }

    pub fn showing_truth(&self) -> bool {
        self.locked && self.truth
    }

    /// The card whose reason shows (after the lock).
    pub fn why(&self) -> Option<usize> {
        self.locked.then_some(self.why)
    }

    /// A press on `row`. Before the lock: pick it, drop the pick, or swap it with the picked row. After: show why
    /// that card matters.
    pub fn tap(&mut self, row: usize) -> bool {
        if row >= CARDS {
            return false;
        }
        if self.locked {
            self.why = self.rows()[row];
            return true;
        }
        match self.picked {
            None => self.picked = Some(row),
            Some(p) if p == row => self.picked = None,
            Some(p) => {
                self.order.swap(p, row);
                self.picked = None;
            }
        }
        true
    }

    /// Move the card on `row` one place up (`-1`) or down (`1`); it stays picked.
    pub fn shift(&mut self, row: usize, by: isize) -> bool {
        let to = row as isize + by;
        if self.locked || row >= CARDS || !(0..CARDS as isize).contains(&to) || by == 0 {
            return false;
        }
        self.order.swap(row, to as usize);
        self.picked = Some(to as usize);
        true
    }

    /// Take the card on `from` out and put it in on `to` (a drag): the cards between close up by one place. Any
    /// pick is dropped.
    pub fn move_to(&mut self, from: usize, to: usize) -> bool {
        if self.locked || from >= CARDS || to >= CARDS || from == to {
            return false;
        }
        if from < to {
            self.order[from..=to].rotate_left(1);
        } else {
            self.order[to..=from].rotate_right(1);
        }
        self.picked = None;
        true
    }

    /// Pick `row` without swapping (the keyboard's cursor); None drops the pick.
    pub fn pick(&mut self, row: Option<usize>) {
        if !self.locked {
            self.picked = row.filter(|r| *r < CARDS);
        }
    }

    pub fn lock(&mut self) -> bool {
        if self.locked {
            return false;
        }
        self.locked = true;
        self.picked = None;
        self.why = self.order[0];
        true
    }

    /// After the lock: between the player's order and the true one.
    pub fn toggle_truth(&mut self) -> bool {
        if self.locked {
            self.truth = !self.truth;
        }
        self.locked
    }

    /// How far the player put `card` from its true place.
    pub fn place(&self, card: usize) -> Place {
        let mine = self.order.iter().position(|c| *c == card).unwrap_or(0);
        let real = self.sorted().iter().position(|c| *c == card).unwrap_or(0);
        match mine.abs_diff(real) {
            0 => Place::Exact,
            1 => Place::Close,
            _ => Place::Off,
        }
    }

    /// (in place, one off, further).
    pub fn tally(&self) -> (usize, usize, usize) {
        let count = |p: Place| (0..CARDS).filter(|c| self.place(*c) == p).count();
        (count(Place::Exact), count(Place::Close), count(Place::Off))
    }

    /// "3/5": cards in their true place.
    pub fn result(&self) -> Option<String> {
        self.locked.then(|| format!("{}/{CARDS}", self.tally().0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::TimeDelta::days(n)
    }

    #[test]
    fn the_pack_has_eighty_milestones_each_told_once() {
        assert!(EVENTS.len() >= 80, "{} milestones", EVENTS.len());
        let titles: HashSet<String> = EVENTS.iter().map(|e| e.title.to_lowercase()).collect();
        assert_eq!(titles.len(), EVENTS.len(), "a title is used twice");
        assert_eq!(EVENTS.iter().map(|e| e.why).collect::<HashSet<_>>().len(), EVENTS.len(), "a reason is used twice");
        for e in EVENTS {
            assert!((-3000..=2025).contains(&e.year) && e.year != 0, "{}: {}", e.title, e.year);
            assert!((8..=40).contains(&e.title.chars().count()), "title does not fit its card: {}", e.title);
            assert!((3..=44).contains(&e.place.chars().count()), "{}: {:?}", e.title, e.place);
            // One or two sentences that fit three lines under the hairline.
            assert!((40..=150).contains(&e.why.chars().count()) && e.why.ends_with('.'), "{}: {} characters", e.title, e.why.chars().count());
            assert!(!e.title.ends_with('.') && !e.title.contains(&e.year.abs().to_string()), "{}", e.title);
            assert!(!e.why.contains('\u{2014}') && !e.place.contains('\u{2014}'));
        }
        // Enough spread for years of days: no year crowds the pack.
        let mut years: Vec<i32> = EVENTS.iter().map(|e| e.year).collect();
        years.sort_unstable();
        assert!(years.windows(4).all(|w| w[0] != w[3]), "four milestones share a year");
        assert_eq!((year_label(1928), year_label(-2560)), ("1928".to_string(), "2560 BC".to_string()));
    }

    #[test]
    fn every_day_deals_five_years_well_apart_and_not_yet_in_order() {
        let mut used = HashSet::new();
        for n in 0..730 {
            let five = events(day(n));
            assert_eq!(five, events(day(n)));
            let mut years: Vec<i32> = five.iter().map(|e| e.year).collect();
            assert!(!years.is_sorted(), "day {n} starts solved");
            years.sort_unstable();
            assert!(years.windows(2).all(|w| w[1] - w[0] >= MIN_GAP), "day {n}: {years:?}");
            used.extend(five.iter().map(|e| e.title));
        }
        assert_eq!(used.len(), EVENTS.len(), "every milestone comes up within two years");
    }

    fn sample() -> Chrono {
        // Years 1928, 1969, 1953, 1968, 1971 on rows 0 to 4: the mockup's locked order.
        let pick = |year: i32| EVENTS.iter().find(|e| e.year == year).unwrap_or_else(|| panic!("no milestone in {year}"));
        Chrono::with([pick(1928), pick(1969), pick(1953), pick(1968), pick(1971)])
    }

    #[test]
    fn locking_scores_each_card_by_how_far_it_is_from_its_place() {
        let mut g = sample();
        assert_eq!(g.sorted(), [0, 2, 3, 1, 4]);
        assert_eq!((g.result(), g.why()), (None, None));
        assert!(g.lock());
        assert!(!g.lock());
        // 1928 and 1971 in place; 1953 and 1968 one off; 1969 two off.
        assert_eq!([0, 1, 2, 3, 4].map(|c| g.place(c)), [Place::Exact, Place::Off, Place::Close, Place::Close, Place::Exact]);
        assert_eq!(g.tally(), (2, 2, 1));
        assert_eq!(g.result().as_deref(), Some("2/5"));
        // The first card's reason shows; a press on another shows that one's.
        assert_eq!(g.why(), Some(0));
        assert!(g.tap(1));
        assert_eq!(g.why(), Some(1));
        // The true order is only a view: the score stays, and a press reads the card on that row.
        assert!(g.toggle_truth());
        assert_eq!(g.rows(), [0, 2, 3, 1, 4]);
        assert!(g.tap(1));
        assert_eq!(g.why(), Some(2));
        assert_eq!(g.tally(), (2, 2, 1));
        g.toggle_truth();
        assert_eq!(g.rows(), [0, 1, 2, 3, 4]);
        assert!(!g.shift(0, 1), "locked: nothing moves");
    }

    #[test]
    fn swaps_and_moves_reach_the_true_order() {
        let mut g = sample();
        assert!(!g.toggle_truth(), "nothing to show before the lock");
        assert!(g.tap(1));
        assert_eq!(g.picked(), Some(1));
        assert!(g.tap(1));
        assert_eq!(g.picked(), None, "a second press drops the pick");
        // Swap rows 1 and 3: 1928, 1968, 1953, 1969, 1971.
        g.tap(1);
        g.tap(3);
        assert_eq!((g.rows(), g.picked()), ([0, 3, 2, 1, 4], None));
        // Move 1968 down one: the moved card stays picked.
        assert!(g.shift(1, 1));
        assert_eq!((g.rows(), g.picked()), ([0, 2, 3, 1, 4], Some(2)));
        assert!(!g.shift(0, -1) && !g.shift(4, 1) && !g.shift(9, 1) && !g.shift(2, 0));
        g.pick(Some(4));
        assert_eq!(g.picked(), Some(4));
        g.pick(Some(7));
        assert_eq!(g.picked(), None);
        assert!(g.lock());
        assert_eq!(g.tally(), (5, 0, 0));
        assert_eq!(g.result().as_deref(), Some("5/5"));
        assert!(!g.tap(9));
    }

    #[test]
    fn a_dragged_card_is_put_in_and_the_rest_close_up() {
        let mut g = sample();
        // Down: the card from the top lands on row 3, and rows 1 to 3 each move up one.
        g.pick(Some(2));
        assert!(g.move_to(0, 3));
        assert_eq!((g.rows(), g.picked()), ([1, 2, 3, 0, 4], None), "a drag drops the pick");
        // Up: back to the top, and the same three move down again.
        assert!(g.move_to(3, 0));
        assert_eq!(g.rows(), [0, 1, 2, 3, 4]);
        // Neighbours simply change places; the ends are reachable.
        assert!(g.move_to(4, 3) && g.move_to(0, 4));
        assert_eq!(g.rows(), [1, 2, 4, 3, 0]);
        // Nowhere to go, or no such row: nothing moves.
        assert!(!g.move_to(2, 2) && !g.move_to(5, 0) && !g.move_to(0, 5));
        assert_eq!(g.rows(), [1, 2, 4, 3, 0]);
        // The 1969 card (two rows late as dealt) dragged to its true row: all five in place.
        let mut g = sample();
        assert!(g.move_to(1, 3));
        assert!(g.lock());
        assert_eq!(g.tally(), (5, 0, 0));
        assert!(!g.move_to(0, 1), "locked: nothing moves");
    }
}
