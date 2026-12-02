//! Digits: six numbers, one target, the four operations on whole numbers. A result takes the place of the second
//! number and the first is used up; subtraction must stay above zero and division must come out exact. The target is
//! made by working forward from the day's own numbers, so it can always be reached.

use chrono::NaiveDate;

use super::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    pub const ALL: [Op; 4] = [Op::Add, Op::Sub, Op::Mul, Op::Div];

    pub fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "\u{2212}",
            Op::Mul => "\u{00D7}",
            Op::Div => "\u{00F7}",
        }
    }

    /// `a op b` when the result is a whole number above zero.
    pub fn apply(self, a: u32, b: u32) -> Option<u32> {
        match self {
            Op::Add => a.checked_add(b),
            Op::Sub => a.checked_sub(b),
            Op::Mul => a.checked_mul(b),
            Op::Div => (b != 0 && a.is_multiple_of(b)).then(|| a / b),
        }
        .filter(|r| *r > 0)
    }
}

/// One line of the trail: "4 × 100 = 400".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub a: u32,
    pub op: Op,
    pub b: u32,
    pub result: u32,
}

/// The day's numbers and target, with the way the target was built (one way to reach it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Puzzle {
    /// Smallest first.
    pub numbers: [u32; 6],
    pub target: u32,
    pub solution: Vec<Step>,
}

const LARGE: [u32; 4] = [25, 50, 75, 100];
pub const TARGET_MIN: u32 = 101;
pub const TARGET_MAX: u32 = 999;

/// The puzzle of `date`.
pub fn puzzle(date: NaiveDate) -> Puzzle {
    let mut rng = Rng::for_day(date, "digits");
    for _ in 0..500 {
        if let Some(p) = attempt(&mut rng) {
            return p;
        }
    }
    // Never reached in practice (a test deals ten years of days); a sound puzzle all the same.
    let step = |a, op: Op, b| Step { a, op, b, result: op.apply(a, b).unwrap_or(0) };
    Puzzle { numbers: [4, 6, 9, 25, 75, 100], target: 431, solution: vec![step(4, Op::Mul, 100), step(400, Op::Add, 25), step(425, Op::Add, 6)] }
}

/// One try: one or two large numbers and small ones (each of 1 to 10 at most twice), then three or four operations
/// that each use the result so far and one more number.
fn attempt(rng: &mut Rng) -> Option<Puzzle> {
    let mut large = LARGE;
    rng.shuffle(&mut large);
    let n_large = 1 + rng.below(2);
    let mut small: Vec<u32> = (1..=10).chain(1..=10).collect();
    rng.shuffle(&mut small);
    let mut numbers = [0u32; 6];
    for (i, slot) in numbers.iter_mut().enumerate() {
        *slot = if i < n_large { large[i] } else { small[i - n_large] };
    }
    numbers.sort_unstable();

    let mut pool = numbers.to_vec();
    rng.shuffle(&mut pool);
    let steps = 3 + rng.below(2);
    let mut value = pool.pop()?;
    let mut solution = Vec::with_capacity(steps);
    for _ in 0..steps {
        let other = pool.pop()?;
        let mut ops = Op::ALL;
        rng.shuffle(&mut ops);
        // The result first or second, whichever the operation allows; dull steps (×1, ÷1, a result already on the
        // table) are passed over.
        let found = ops.iter().find_map(|&op| {
            [(value, other), (other, value)].into_iter().find_map(|(a, b)| {
                let r = op.apply(a, b)?;
                let dull = matches!(op, Op::Mul | Op::Div) && (a == 1 || b == 1) || r == a || r == b || r > 9999;
                (!dull).then_some(Step { a, op, b, result: r })
            })
        })?;
        value = found.result;
        solution.push(found);
    }
    // The target is new on the table only with the last step: no shorter way hides inside its own solution.
    let early = solution[..solution.len() - 1].iter().any(|s| s.result == value);
    let ok = (TARGET_MIN..=TARGET_MAX).contains(&value) && !numbers.contains(&value) && !early;
    ok.then_some(Puzzle { numbers, target: value, solution })
}

/// What a press on a number did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    /// Nothing to do there (a used-up place, or the game is over).
    Ignored,
    /// The number is picked (as the first number, or instead of the one picked before).
    Picked,
    /// The pick was dropped.
    Cleared,
    /// The operation ran; its result stands where the second number stood.
    Applied(u32),
    /// The operation has no whole result above zero.
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digits {
    puzzle: Puzzle,
    /// The six places; None once a number is used up.
    tiles: [Option<u32>; 6],
    steps: Vec<Step>,
    /// The places before each step, for undo.
    before: Vec<[Option<u32>; 6]>,
    first: Option<usize>,
    op: Option<Op>,
    /// Where the newest result stands (drawn with a pop).
    fresh: Option<usize>,
}

impl Digits {
    pub fn new(date: NaiveDate) -> Self {
        Self::with(puzzle(date))
    }

    pub fn with(puzzle: Puzzle) -> Self {
        let tiles = puzzle.numbers.map(Some);
        Self { puzzle, tiles, steps: Vec::new(), before: Vec::new(), first: None, op: None, fresh: None }
    }

    pub fn puzzle(&self) -> &Puzzle {
        &self.puzzle
    }

    pub fn target(&self) -> u32 {
        self.puzzle.target
    }

    pub fn tiles(&self) -> &[Option<u32>; 6] {
        &self.tiles
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    pub fn first(&self) -> Option<usize> {
        self.first
    }

    pub fn op(&self) -> Option<Op> {
        self.op
    }

    pub fn fresh(&self) -> Option<usize> {
        self.fresh
    }

    /// The target stands on the table.
    pub fn solved(&self) -> bool {
        self.tiles.contains(&Some(self.puzzle.target))
    }

    /// The number on the table nearest the target, and how far it is.
    pub fn closest(&self) -> (u32, u32) {
        let t = self.puzzle.target;
        self.tiles.iter().flatten().map(|&v| (v, v.abs_diff(t))).min_by_key(|&(v, d)| (d, std::cmp::Reverse(v))).unwrap_or((0, t))
    }

    /// A press on place `i`: pick the first number, or run the chosen operation on it.
    pub fn tap(&mut self, i: usize) -> Tap {
        if self.solved() || i >= 6 || self.tiles[i].is_none() {
            return Tap::Ignored;
        }
        let (Some(first), Some(op)) = (self.first, self.op) else {
            let again = self.first == Some(i);
            self.first = (!again).then_some(i);
            self.op = None;
            return if again { Tap::Cleared } else { Tap::Picked };
        };
        if first == i {
            self.first = None;
            self.op = None;
            return Tap::Cleared;
        }
        let (Some(a), Some(b)) = (self.tiles[first], self.tiles[i]) else { return Tap::Ignored };
        let Some(result) = op.apply(a, b) else { return Tap::Invalid };
        self.before.push(self.tiles);
        self.tiles[first] = None;
        self.tiles[i] = Some(result);
        self.steps.push(Step { a, op, b, result });
        // The result stays picked, ready for the next operation.
        self.first = Some(i);
        self.op = None;
        self.fresh = Some(i);
        Tap::Applied(result)
    }

    /// Choose the operation (once a first number is picked); the same one again drops it.
    pub fn choose(&mut self, op: Op) -> bool {
        if self.solved() || self.first.is_none() {
            return false;
        }
        self.op = (self.op != Some(op)).then_some(op);
        true
    }

    /// Take the last step back.
    pub fn undo(&mut self) -> bool {
        let Some(tiles) = self.before.pop() else { return false };
        self.tiles = tiles;
        self.steps.pop();
        self.first = None;
        self.op = None;
        self.fresh = None;
        true
    }

    /// The table as dealt.
    pub fn reset(&mut self) {
        *self = Self::with(self.puzzle.clone());
    }

    /// "Exact · 4 steps", once solved.
    pub fn result(&self) -> Option<String> {
        let n = self.steps.len();
        self.solved().then(|| format!("Exact \u{00B7} {n} step{}", if n == 1 { "" } else { "s" }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + TimeDelta::days(n)
    }

    /// Play `steps` through the public presses, finding each number on the table.
    fn play(game: &mut Digits, steps: &[Step]) {
        for s in steps {
            // The last result stays picked: drop the pick so each step starts clean.
            if let Some(picked) = game.first() {
                assert_eq!(game.tap(picked), Tap::Cleared);
            }
            let a = game.tiles().iter().position(|t| *t == Some(s.a)).expect("first number on the table");
            assert_eq!(game.tap(a), Tap::Picked);
            assert!(game.choose(s.op));
            let b = game.tiles().iter().enumerate().position(|(i, t)| i != a && *t == Some(s.b)).expect("second number on the table");
            assert_eq!(game.tap(b), Tap::Applied(s.result));
        }
    }

    /// Every value that can be made from `tiles`, by trying every pair and operation.
    fn reachable(tiles: &[u32], target: u32) -> bool {
        if tiles.contains(&target) {
            return true;
        }
        for i in 0..tiles.len() {
            for j in 0..tiles.len() {
                if i == j {
                    continue;
                }
                for op in Op::ALL {
                    // Addition and multiplication once per pair.
                    if matches!(op, Op::Add | Op::Mul) && i > j {
                        continue;
                    }
                    let Some(r) = op.apply(tiles[i], tiles[j]) else { continue };
                    let mut next: Vec<u32> = tiles.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, v)| *v).collect();
                    next.push(r);
                    if reachable(&next, target) {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[test]
    fn operations_keep_whole_numbers_above_zero() {
        assert_eq!(Op::Add.apply(4, 100), Some(104));
        assert_eq!(Op::Sub.apply(100, 4), Some(96));
        assert_eq!((Op::Sub.apply(4, 100), Op::Sub.apply(7, 7)), (None, None));
        assert_eq!(Op::Mul.apply(4, 100), Some(400));
        assert_eq!(Op::Mul.apply(u32::MAX, 2), None);
        assert_eq!(Op::Div.apply(100, 4), Some(25));
        assert_eq!((Op::Div.apply(100, 3), Op::Div.apply(4, 100), Op::Div.apply(4, 0)), (None, None, None));
        assert_eq!(Op::ALL.map(Op::symbol), ["+", "−", "×", "÷"]);
    }

    #[test]
    fn every_day_of_a_year_has_a_target_that_can_be_reached() {
        let mut targets = std::collections::HashSet::new();
        for n in 0..366 {
            let p = puzzle(day(n));
            assert_eq!(p, puzzle(day(n)), "the same day deals the same puzzle");
            assert!((TARGET_MIN..=TARGET_MAX).contains(&p.target), "day {n}: target {}", p.target);
            assert!(p.numbers.is_sorted() && p.numbers.iter().all(|v| (1..=10).contains(v) || LARGE.contains(v)), "day {n}: {:?}", p.numbers);
            let large = p.numbers.iter().filter(|v| LARGE.contains(v)).count();
            assert!((1..=2).contains(&large), "day {n}: {:?}", p.numbers);
            assert!((1..=10).all(|v| p.numbers.iter().filter(|x| **x == v).count() <= 2));
            assert!((3..=4).contains(&p.solution.len()));
            assert!(!p.numbers.contains(&p.target));
            // Its own way to the target, pressed out on the real table, ends exactly on it.
            let mut g = Digits::with(p.clone());
            assert!(!g.solved());
            play(&mut g, &p.solution);
            assert!(g.solved(), "day {n}: {p:?}");
            assert_eq!(g.closest(), (p.target, 0));
            assert_eq!(g.result(), Some(format!("Exact · {} steps", p.solution.len())));
            targets.insert((p.numbers, p.target));
        }
        assert!(targets.len() > 360, "days should differ: {} distinct", targets.len());
    }

    #[test]
    fn ten_years_of_days_never_need_the_spare_puzzle() {
        for n in (0..3660).step_by(7) {
            let mut rng = Rng::for_day(day(n), "digits");
            assert!((0..500).any(|_| attempt(&mut rng).is_some()), "day {n}");
        }
    }

    #[test]
    fn a_search_over_every_move_agrees_the_targets_are_reachable() {
        // Independent of how the puzzle was built: brute force over all pairs and operations.
        for n in (0..366).step_by(13) {
            let p = puzzle(day(n));
            assert!(reachable(&p.numbers, p.target), "day {n}: {p:?}");
        }
        assert!(!reachable(&[1, 1, 2], 999));
    }

    fn sample() -> Digits {
        Digits::with(Puzzle { numbers: [4, 6, 9, 25, 75, 100], target: 431, solution: Vec::new() })
    }

    #[test]
    fn presses_pick_operate_and_chain_from_the_result() {
        let mut g = sample();
        assert_eq!(g.closest(), (100, 331));
        assert!(!g.choose(Op::Mul), "an operation needs a first number");
        assert_eq!(g.tap(0), Tap::Picked);
        assert_eq!(g.tap(1), Tap::Picked, "without an operation a press moves the pick");
        assert_eq!(g.tap(1), Tap::Cleared);
        assert_eq!(g.tap(0), Tap::Picked);
        assert!(g.choose(Op::Mul));
        assert_eq!(g.tap(5), Tap::Applied(400));
        assert_eq!(g.tiles(), &[None, Some(6), Some(9), Some(25), Some(75), Some(400)]);
        assert_eq!((g.first(), g.op(), g.fresh()), (Some(5), None, Some(5)));
        assert_eq!(g.closest(), (400, 31));
        assert_eq!(g.tap(0), Tap::Ignored, "a used-up place");
        // 400 + 25 = 425, + 6 = 431.
        assert!(g.choose(Op::Add));
        assert_eq!(g.tap(3), Tap::Applied(425));
        assert!(g.choose(Op::Add));
        assert_eq!(g.tap(1), Tap::Applied(431));
        assert!(g.solved());
        assert_eq!(g.result().as_deref(), Some("Exact · 3 steps"));
        assert_eq!(g.steps().last(), Some(&Step { a: 425, op: Op::Add, b: 6, result: 431 }));
        assert_eq!((g.tap(2), g.choose(Op::Add)), (Tap::Ignored, false), "solved: the table is closed");
    }

    #[test]
    fn invalid_operations_change_nothing_and_undo_and_reset_walk_back() {
        let mut g = sample();
        g.tap(0);
        g.choose(Op::Sub);
        assert_eq!(g.tap(5), Tap::Invalid, "4 − 100");
        assert_eq!((g.steps().len(), g.first(), g.op()), (0, Some(0), Some(Op::Sub)));
        g.choose(Op::Div);
        assert_eq!(g.tap(1), Tap::Invalid, "4 ÷ 6");
        assert!(g.choose(Op::Div), "the same operation again drops it");
        assert_eq!(g.op(), None);
        g.choose(Op::Add);
        assert_eq!(g.tap(0), Tap::Cleared, "the first number again drops the pick");
        assert!(!g.undo(), "nothing to take back yet");

        g.tap(5);
        g.choose(Op::Div);
        assert_eq!(g.tap(0), Tap::Applied(25));
        g.choose(Op::Mul);
        assert_eq!(g.tap(2), Tap::Applied(225));
        assert_eq!(g.steps().len(), 2);
        assert!(g.undo());
        assert_eq!(g.tiles(), &[Some(25), Some(6), Some(9), Some(25), Some(75), None]);
        assert_eq!((g.steps().len(), g.first(), g.fresh()), (1, None, None));
        g.reset();
        assert_eq!(g, sample());
        assert_eq!(g.result(), None);
    }
}
