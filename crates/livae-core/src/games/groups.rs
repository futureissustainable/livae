//! Groups: sixteen words that sort into four hidden groups of four. Four mistakes end it; a guess with three of a
//! group's words is "one away". The boards are written by hand (`packs::groups`), one a day, each with words that
//! seem to belong to more than one group.

use chrono::NaiveDate;

use super::packs::groups::BOARDS;
use super::{rotation, Rng};

pub const MISTAKES: u8 = 4;

/// One hidden group. Its place in the board is its difficulty: 0 the plainest, 3 the trickiest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    pub title: &'static str,
    pub words: [&'static str; 4],
}

pub type Board = [Group; 4];

/// The board of `date`.
pub fn board(date: NaiveDate) -> &'static Board {
    &BOARDS[rotation(date, "groups", BOARDS.len(), 1)[0]]
}

/// What a guess of four words came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guess {
    /// Fewer than four words picked.
    Incomplete,
    /// These four were tried before: no mistake counted twice.
    Repeated,
    /// A whole group (its place in the board).
    Correct(usize),
    /// Three of the four belong together.
    OneAway,
    Wrong,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Groups {
    board: &'static Board,
    /// The words still on the grid, as (group, word) places, in the order shown.
    grid: Vec<(usize, usize)>,
    /// Picked words, as places in `grid`.
    picked: Vec<usize>,
    /// Groups found, or shown after the last mistake, in that order.
    solved: Vec<usize>,
    /// How many of `solved` the player found.
    found: usize,
    mistakes: u8,
    /// Wrong guesses so far (sorted word lists), so a repeat costs nothing.
    tried: Vec<Vec<&'static str>>,
    rng: Rng,
}

impl Groups {
    pub fn new(date: NaiveDate) -> Self {
        Self::with(board(date), Rng::for_day(date, "groups/order"))
    }

    pub fn with(board: &'static Board, mut rng: Rng) -> Self {
        let mut grid: Vec<(usize, usize)> = (0..4).flat_map(|g| (0..4).map(move |w| (g, w))).collect();
        rng.shuffle(&mut grid);
        Self { board, grid, picked: Vec::new(), solved: Vec::new(), found: 0, mistakes: 0, tried: Vec::new(), rng }
    }

    pub fn board(&self) -> &'static Board {
        self.board
    }

    /// The words on the grid, in the order shown.
    pub fn words(&self) -> Vec<&'static str> {
        self.grid.iter().map(|&(g, w)| self.board[g].words[w]).collect()
    }

    pub fn picked(&self) -> &[usize] {
        &self.picked
    }

    pub fn is_picked(&self, i: usize) -> bool {
        self.picked.contains(&i)
    }

    /// The groups to show as banners, in the order they came up.
    pub fn solved(&self) -> &[usize] {
        &self.solved
    }

    pub fn found(&self) -> usize {
        self.found
    }

    pub fn mistakes(&self) -> u8 {
        self.mistakes
    }

    pub fn won(&self) -> bool {
        self.found == 4
    }

    pub fn over(&self) -> bool {
        self.grid.is_empty()
    }

    /// Pick or drop the word at grid place `i`; a fifth pick is refused.
    pub fn toggle(&mut self, i: usize) -> bool {
        if self.over() || i >= self.grid.len() {
            return false;
        }
        if let Some(at) = self.picked.iter().position(|p| *p == i) {
            self.picked.remove(at);
            return true;
        }
        if self.picked.len() == 4 {
            return false;
        }
        self.picked.push(i);
        true
    }

    pub fn deselect(&mut self) {
        self.picked.clear();
    }

    /// Mix the grid; the picked words stay picked.
    pub fn shuffle(&mut self) {
        let picked: Vec<(usize, usize)> = self.picked.iter().map(|&i| self.grid[i]).collect();
        self.rng.shuffle(&mut self.grid);
        self.picked = picked.iter().filter_map(|p| self.grid.iter().position(|g| g == p)).collect();
    }

    pub fn submit(&mut self) -> Guess {
        if self.over() || self.picked.len() != 4 {
            return Guess::Incomplete;
        }
        let places: Vec<(usize, usize)> = self.picked.iter().map(|&i| self.grid[i]).collect();
        let group = places[0].0;
        if places.iter().all(|p| p.0 == group) {
            self.take(group);
            self.found += 1;
            // The last four can only be the last group.
            if self.grid.len() == 4 {
                let last = self.grid[0].0;
                self.take(last);
                self.found += 1;
            }
            return Guess::Correct(group);
        }
        let mut words: Vec<&'static str> = places.iter().map(|&(g, w)| self.board[g].words[w]).collect();
        words.sort_unstable();
        if self.tried.contains(&words) {
            return Guess::Repeated;
        }
        self.tried.push(words);
        self.mistakes += 1;
        let one_away = (0..4).any(|g| places.iter().filter(|p| p.0 == g).count() == 3);
        if self.mistakes >= MISTAKES {
            // Out of mistakes: the rest is shown, plainest first.
            let mut rest: Vec<usize> = (0..4).filter(|g| !self.solved.contains(g)).collect();
            rest.sort_unstable();
            for g in rest {
                self.take(g);
            }
        }
        if one_away { Guess::OneAway } else { Guess::Wrong }
    }

    fn take(&mut self, group: usize) {
        self.grid.retain(|p| p.0 != group);
        self.picked.clear();
        if !self.solved.contains(&group) {
            self.solved.push(group);
        }
    }

    /// "4/4", "4/4 · 2 misses", or "2/4" when the mistakes ran out.
    pub fn result(&self) -> Option<String> {
        if !self.over() {
            return None;
        }
        Some(match (self.won(), self.mistakes) {
            (true, 0) => "4/4".to_string(),
            (true, 1) => "4/4 \u{00B7} 1 miss".to_string(),
            (true, n) => format!("4/4 \u{00B7} {n} misses"),
            (false, _) => format!("{}/4", self.found),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::TimeDelta::days(n)
    }

    /// Grid places of `count` words of group `g`.
    fn of(game: &Groups, g: usize, count: usize) -> Vec<usize> {
        let words = game.words();
        game.board()[g].words.iter().take(count).filter_map(|w| words.iter().position(|x| x == w)).collect()
    }

    fn pick(game: &mut Groups, places: &[usize]) {
        game.deselect();
        for &p in places {
            assert!(game.toggle(p));
        }
    }

    #[test]
    fn the_pack_has_forty_sound_boards_and_no_repeats() {
        assert!(BOARDS.len() >= 40, "{} boards", BOARDS.len());
        let mut titles = HashSet::new();
        let mut sets = HashSet::new();
        for (n, board) in BOARDS.iter().enumerate() {
            let words: Vec<&str> = board.iter().flat_map(|g| g.words).collect();
            assert_eq!(words.iter().collect::<HashSet<_>>().len(), 16, "board {n} repeats a word: {words:?}");
            for g in board {
                assert!(titles.insert(g.title.to_lowercase()), "group title used twice: {}", g.title);
                assert!(!g.title.is_empty() && g.title.chars().count() <= 34, "title too long for its banner: {}", g.title);
                let mut set = g.words.to_vec();
                set.sort_unstable();
                assert!(sets.insert(set), "group used twice: {}", g.title);
                for w in g.words {
                    let fits = (2..=10).contains(&w.chars().count());
                    assert!(fits && w.chars().all(|c| c.is_ascii_uppercase() || c == '-'), "board {n}: {w:?} does not fit a tile");
                }
            }
        }
    }

    #[test]
    fn forty_days_show_forty_different_boards() {
        let seen: HashSet<*const Board> = (0..40).map(|n| board(day(n)) as *const Board).collect();
        assert_eq!(seen.len(), 40);
        assert!(std::ptr::eq(board(day(3)), board(day(3))));
        // The grid's order is the day's too, and holds all sixteen words.
        let (a, b) = (Groups::new(day(3)), Groups::new(day(3)));
        assert_eq!(a.words(), b.words());
        assert_eq!(a.words().iter().collect::<HashSet<_>>().len(), 16);
        let dealt: Vec<&str> = a.board().iter().flat_map(|g| g.words).collect();
        assert_ne!(a.words(), dealt, "the grid is mixed");
    }

    #[test]
    fn four_right_guesses_win_and_the_last_group_falls_by_itself() {
        let mut g = Groups::new(day(0));
        assert_eq!(g.submit(), Guess::Incomplete);
        for group in [2, 0, 3] {
            let places = of(&g, group, 4);
            pick(&mut g, &places);
            assert!(!g.toggle((0..g.words().len()).find(|i| !g.is_picked(*i)).unwrap()), "a fifth word is refused");
            assert_eq!(g.submit(), Guess::Correct(group));
            assert!(g.picked().is_empty());
        }
        assert_eq!(g.solved(), [2, 0, 3, 1]);
        assert!(g.won() && g.over());
        assert_eq!((g.found(), g.mistakes()), (4, 0));
        assert_eq!(g.result().as_deref(), Some("4/4"));
        assert!(!g.toggle(0));
        assert_eq!(g.submit(), Guess::Incomplete);
    }

    #[test]
    fn three_of_a_group_is_one_away_and_a_repeat_costs_nothing() {
        let mut g = Groups::new(day(1));
        let mut near = of(&g, 0, 3);
        near.extend(of(&g, 1, 1));
        pick(&mut g, &near);
        assert_eq!(g.submit(), Guess::OneAway);
        assert_eq!(g.mistakes(), 1);
        assert_eq!(g.picked().len(), 4, "a wrong guess stays picked");
        assert_eq!(g.submit(), Guess::Repeated);
        assert_eq!(g.mistakes(), 1);
        // Two and two is plainly wrong; shuffling keeps the pick.
        let mut split = of(&g, 2, 2);
        split.extend(of(&g, 3, 2));
        pick(&mut g, &split);
        let before: Vec<&str> = g.picked().iter().map(|&i| g.words()[i]).collect();
        g.shuffle();
        let mut after: Vec<&str> = g.picked().iter().map(|&i| g.words()[i]).collect();
        let mut sorted = before.clone();
        sorted.sort_unstable();
        after.sort_unstable();
        assert_eq!(after, sorted);
        assert_eq!(g.submit(), Guess::Wrong);
        assert_eq!(g.mistakes(), 2);
        assert!(g.toggle(g.picked()[0]), "a picked word can be dropped");
        assert_eq!(g.picked().len(), 3);
        assert_eq!(g.result(), None);
        // One group found with two misses, then the win counts them.
        for group in 0..3 {
            let places = of(&g, group, 4);
            pick(&mut g, &places);
            assert_eq!(g.submit(), Guess::Correct(group));
        }
        assert_eq!(g.result().as_deref(), Some("4/4 · 2 misses"));
    }

    #[test]
    fn the_fourth_mistake_shows_the_rest() {
        let mut g = Groups::new(day(2));
        let places = of(&g, 3, 4);
        pick(&mut g, &places);
        assert_eq!(g.submit(), Guess::Correct(3));
        // Four different wrong guesses: 2 + 2 across the remaining groups, in different mixes.
        let mixes: [[(usize, usize); 2]; 4] = [[(0, 0), (1, 0)], [(0, 1), (2, 0)], [(1, 1), (2, 1)], [(0, 2), (1, 2)]];
        for (n, mix) in mixes.iter().enumerate() {
            let words = g.words();
            let mut places = Vec::new();
            for &(group, skip) in mix {
                let own: Vec<usize> = g.board()[group].words.iter().filter_map(|w| words.iter().position(|x| x == w)).collect();
                places.extend(own.into_iter().cycle().skip(skip).take(2));
            }
            pick(&mut g, &places);
            assert_eq!(g.submit(), Guess::Wrong, "guess {n}");
        }
        assert_eq!(g.mistakes(), MISTAKES);
        assert!(g.over() && !g.won());
        assert_eq!(g.solved(), [3, 0, 1, 2], "the rest comes plainest first");
        assert_eq!(g.result().as_deref(), Some("1/4"));
    }
}
