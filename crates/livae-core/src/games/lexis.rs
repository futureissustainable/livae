//! Lexis: find the day's five-letter word in six tries. Each try is marked letter by letter: in place, in the word
//! but elsewhere, or not in it. A letter counts only as often as the answer holds it.

use chrono::NaiveDate;

use super::packs::lexis::{SOLUTIONS, WORDS};
use super::rotation;

pub const LETTERS: usize = 5;
pub const TRIES: usize = 6;

/// British spellings the American list lacks; a guess may be any of them too.
const ALSO: [&str; 6] = ["fibre", "kerbs", "litre", "metre", "mitre", "tyres"];

/// How a letter of a guess stands, the weakest first (the keyboard keeps a letter's best).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mark {
    /// Not in the word (or no more of it than already marked).
    Absent,
    /// In the word, somewhere else.
    Present,
    /// In its place.
    Correct,
}

/// Mark `guess` against `answer` (both five ASCII letters, any case). In-place letters are marked first; each
/// remaining letter of the answer can then answer one out-of-place letter of the guess, from the left.
pub fn score(guess: &str, answer: &str) -> [Mark; LETTERS] {
    let (g, a) = (letters(guess), letters(answer));
    let mut marks = [Mark::Absent; LETTERS];
    let mut left = [0u8; 26];
    for i in 0..LETTERS {
        if g[i] == a[i] {
            marks[i] = Mark::Correct;
        } else if let Some(slot) = left.get_mut(a[i] as usize) {
            *slot += 1;
        }
    }
    for i in 0..LETTERS {
        if marks[i] != Mark::Correct && let Some(slot) = left.get_mut(g[i] as usize) && *slot > 0 {
            *slot -= 1;
            marks[i] = Mark::Present;
        }
    }
    marks
}

/// The word as letter numbers (a = 0); anything else (a short word, a digit) becomes a number no letter has.
fn letters(word: &str) -> [u8; LETTERS] {
    let mut out = [u8::MAX; LETTERS];
    for (slot, c) in out.iter_mut().zip(word.chars()) {
        if c.is_ascii_alphabetic() {
            *slot = c.to_ascii_lowercase() as u8 - b'a';
        }
    }
    out
}

/// The answer of `date`, lower case.
pub fn answer(date: NaiveDate) -> &'static str {
    SOLUTIONS[rotation(date, "lexis", SOLUTIONS.len(), 1)[0]]
}

/// A guess may be any word of the list, any answer, and a few British spellings.
pub fn accepted(word: &str) -> bool {
    let w = word.to_ascii_lowercase();
    if w.len() != LETTERS || !w.bytes().all(|b| b.is_ascii_lowercase()) {
        return false;
    }
    // One word a line, sorted, all five letters: line `i` starts at byte `6 * i`.
    let bytes = WORDS.as_bytes();
    let (mut lo, mut hi) = (0, bytes.len().div_ceil(LETTERS + 1));
    while lo < hi {
        let mid = (lo + hi) / 2;
        match bytes.get(mid * (LETTERS + 1)..mid * (LETTERS + 1) + LETTERS).map(|line| line.cmp(w.as_bytes())) {
            Some(std::cmp::Ordering::Equal) => return true,
            Some(std::cmp::Ordering::Less) => lo = mid + 1,
            _ => hi = mid,
        }
    }
    SOLUTIONS.binary_search(&w.as_str()).is_ok() || ALSO.contains(&w.as_str())
}

/// What Enter did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entered {
    /// Fewer than five letters.
    Short,
    /// Five letters that are no word.
    Unknown,
    /// A try, marked; the game goes on.
    Marked,
    Won,
    /// The sixth try missed.
    Lost,
    /// The game is over.
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lexis {
    answer: String,
    /// The tries so far, upper case, with their marks.
    rows: Vec<(String, [Mark; LETTERS])>,
    /// The letters typed for the next try, upper case.
    typing: String,
}

impl Lexis {
    pub fn new(date: NaiveDate) -> Self {
        Self::with(answer(date))
    }

    pub fn with(answer: &str) -> Self {
        Self { answer: answer.to_ascii_uppercase(), rows: Vec::new(), typing: String::new() }
    }

    /// Upper case.
    pub fn answer(&self) -> &str {
        &self.answer
    }

    pub fn rows(&self) -> &[(String, [Mark; LETTERS])] {
        &self.rows
    }

    pub fn typing(&self) -> &str {
        &self.typing
    }

    pub fn won(&self) -> bool {
        self.rows.last().is_some_and(|(w, _)| *w == self.answer)
    }

    pub fn over(&self) -> bool {
        self.won() || self.rows.len() >= TRIES
    }

    /// Type a letter; anything else, a sixth letter and a finished game are ignored.
    pub fn letter(&mut self, c: char) -> bool {
        if self.over() || !c.is_ascii_alphabetic() || self.typing.len() >= LETTERS {
            return false;
        }
        self.typing.push(c.to_ascii_uppercase());
        true
    }

    pub fn backspace(&mut self) -> bool {
        !self.over() && self.typing.pop().is_some()
    }

    pub fn enter(&mut self) -> Entered {
        if self.over() {
            return Entered::Closed;
        }
        if self.typing.len() < LETTERS {
            return Entered::Short;
        }
        if !accepted(&self.typing) {
            return Entered::Unknown;
        }
        let word = std::mem::take(&mut self.typing);
        let marks = score(&word, &self.answer);
        self.rows.push((word, marks));
        if self.won() {
            Entered::Won
        } else if self.rows.len() >= TRIES {
            Entered::Lost
        } else {
            Entered::Marked
        }
    }

    /// The best mark a letter has earned in any try, for the keyboard; None while untried.
    pub fn key(&self, letter: char) -> Option<Mark> {
        let letter = letter.to_ascii_uppercase();
        self.rows.iter().flat_map(|(w, m)| w.chars().zip(m.iter())).filter(|(c, _)| *c == letter).map(|(_, m)| *m).max()
    }

    /// "3/6" when found on the third try, "X/6" when not found.
    pub fn result(&self) -> Option<String> {
        self.over().then(|| if self.won() { format!("{}/{TRIES}", self.rows.len()) } else { format!("X/{TRIES}") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Mark::{Absent as X, Correct as G, Present as Y};

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::TimeDelta::days(n)
    }

    #[test]
    fn plain_scoring() {
        assert_eq!(score("PRISM", "PRISM"), [G; 5]);
        assert_eq!(score("CRANE", "PRISM"), [X, G, X, X, X]);
        assert_eq!(score("DRIPS", "PRISM"), [X, G, G, Y, Y]);
        assert_eq!(score("vocal", "PRISM"), [X; 5]);
        assert_eq!(score("prism", "Prism"), [G; 5], "case does not matter");
    }

    #[test]
    fn a_letter_counts_only_as_often_as_the_answer_holds_it() {
        // One E in the answer: only one E of the guess is marked, and the one in place wins.
        assert_eq!(score("EERIE", "CRANE"), [X, X, Y, X, G]);
        assert_eq!(score("GEESE", "CRANE"), [X, X, X, X, G]);
        assert_eq!(score("EATEN", "CRANE"), [Y, Y, X, X, Y]);
        // Two of a letter in the guess, one in the answer, none in place: the left one is marked.
        assert_eq!(score("ALLOY", "PLANE"), [Y, G, X, X, X]);
        assert_eq!(score("LLAMA", "PLANE"), [X, G, G, X, X], "the L in place uses up the answer's only L");
        assert_eq!(score("SPEED", "ERASE"), [Y, X, Y, Y, X]);
        assert_eq!(score("SPEED", "ABIDE"), [X, X, Y, X, Y]);
        assert_eq!(score("SPEED", "STEAL"), [G, X, G, X, X]);
        assert_eq!(score("SPEED", "CREPE"), [X, Y, G, Y, X]);
        // Two in the answer, three in the guess.
        assert_eq!(score("MAMMA", "MADAM"), [G, G, Y, X, Y]);
        assert_eq!(score("EERIE", "GEESE"), [Y, G, X, X, G]);
        // Two in the answer, one in the guess.
        assert_eq!(score("ROBOT", "FLOOR"), [Y, Y, X, G, X]);
        assert_eq!(score("BOOST", "ROBOT"), [Y, G, Y, X, G]);
        assert_eq!(score("ABBEY", "BABES"), [Y, Y, G, G, X]);
    }

    #[test]
    fn scoring_never_marks_more_of_a_letter_than_the_answer_has() {
        // Every pair of a spread of answers: marks per letter never exceed the answer's count, and a guess equal to
        // the answer is all in place.
        let words: Vec<&str> = SOLUTIONS.iter().step_by(7).copied().collect();
        for a in &words {
            assert_eq!(score(a, a), [G; 5]);
            for g in &words {
                let m = score(g, a);
                for c in b'a'..=b'z' {
                    let marked = g.bytes().zip(m).filter(|(b, m)| *b == c && *m != X).count();
                    let have = a.bytes().filter(|b| *b == c).count();
                    assert!(marked <= have, "{g} against {a}: {m:?}");
                }
                for (i, mark) in m.iter().enumerate() {
                    assert_eq!(*mark == G, g.as_bytes()[i] == a.as_bytes()[i], "{g} against {a}");
                }
            }
        }
    }

    #[test]
    fn the_answers_are_300_plain_words_and_every_one_can_be_guessed() {
        assert!(SOLUTIONS.len() >= 300, "{} answers", SOLUTIONS.len());
        assert!(SOLUTIONS.is_sorted() && SOLUTIONS.windows(2).all(|w| w[0] != w[1]), "sorted, no repeats");
        for w in SOLUTIONS {
            assert!(w.len() == 5 && w.bytes().all(|b| b.is_ascii_lowercase()), "{w:?}");
            assert!(accepted(w), "{w} is an answer but no guess");
        }
        // The guess list: sorted lines of five letters, thousands of them.
        let lines: Vec<&str> = WORDS.lines().collect();
        assert!(lines.len() > 4000, "{} words", lines.len());
        assert!(lines.is_sorted() && lines.iter().all(|w| w.len() == 5 && w.bytes().all(|b| b.is_ascii_lowercase())));
        assert_eq!(WORDS.len(), lines.len() * 6, "one word and one line end per line");
        for w in ["about", "zebra", "CRANE", "Table", "fibre", "mitre", lines[0], lines[lines.len() - 1]] {
            assert!(accepted(w), "{w}");
        }
        for w in ["xqzvk", "abou", "abouts", "ab0ut", "", "about "] {
            assert!(!accepted(w), "{w:?}");
        }
    }

    #[test]
    fn a_year_of_days_has_a_year_of_different_answers() {
        let year: std::collections::HashSet<&str> = (0..365).map(|n| answer(day(n))).collect();
        assert_eq!(year.len(), 365);
        assert_eq!(answer(day(40)), answer(day(40)));
        assert_eq!(Lexis::new(day(40)).answer(), answer(day(40)).to_uppercase());
    }

    fn type_word(g: &mut Lexis, word: &str) -> Entered {
        word.chars().for_each(|c| {
            g.letter(c);
        });
        g.enter()
    }

    #[test]
    fn typing_entering_and_winning() {
        let mut g = Lexis::with("prism");
        assert_eq!(g.enter(), Entered::Short);
        assert!(g.letter('c') && g.letter('R'));
        assert!(!g.letter('1') && !g.letter(' '));
        assert_eq!(g.typing(), "CR");
        assert!(g.backspace());
        assert_eq!(type_word(&mut g, "xqzv"), Entered::Unknown);
        assert_eq!(g.typing(), "CXQZV", "an unknown word stays to be corrected");
        assert!(!g.letter('a'), "five letters is all");
        (0..5).for_each(|_| {
            g.backspace();
        });
        assert!(!g.backspace());
        assert_eq!(type_word(&mut g, "crane"), Entered::Marked);
        assert_eq!(type_word(&mut g, "drips"), Entered::Marked);
        assert_eq!(g.rows()[1], ("DRIPS".to_string(), [X, G, G, Y, Y]));
        // The keyboard keeps each letter's best mark.
        assert_eq!((g.key('r'), g.key('P'), g.key('c'), g.key('z')), (Some(G), Some(Y), Some(X), None));
        assert_eq!(g.result(), None);
        assert_eq!(type_word(&mut g, "prism"), Entered::Won);
        assert!(g.won() && g.over());
        assert_eq!(g.key('p'), Some(G), "found in place later: the key turns");
        assert_eq!(g.result().as_deref(), Some("3/6"));
        assert_eq!((g.letter('a'), g.backspace(), g.enter()), (false, false, Entered::Closed));
    }

    #[test]
    fn six_misses_end_it() {
        let mut g = Lexis::with("prism");
        for (n, w) in ["crane", "about", "under", "light", "movie"].iter().enumerate() {
            assert_eq!(type_word(&mut g, w), Entered::Marked, "try {n}");
        }
        assert_eq!(type_word(&mut g, "sword"), Entered::Lost);
        assert!(g.over() && !g.won());
        assert_eq!(g.result().as_deref(), Some("X/6"));
    }
}
