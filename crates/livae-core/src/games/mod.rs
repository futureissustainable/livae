//! The daily brain games behind the evening note: eight short puzzles, each dealt from the date alone, so the Mac
//! and the PC serve the same ones without any network. Each game is a small engine here (rules, scoring, its pack
//! of puzzles); `view` lays every game out once for both apps, which only draw it and pass the clicks and keys on.
//! What was finished today is kept in `games-state.json` (`state`), never in the journal file.

pub mod dial;
pub mod digits;
pub mod groups;
pub mod lexis;
pub mod pulse;
mod packs;
mod rng;
pub mod state;
pub mod timeline;
pub mod trivia;
pub mod verdict;
pub mod view;

pub use rng::{day_index, rotation, seed, Rng};

use crate::icons::Icon;

/// The eight games, in the picker's order (two columns, read across).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GameId {
    Digits,
    Groups,
    Lexis,
    Pulse,
    Chrono,
    Dial,
    Verdict,
    Trivia,
}

impl GameId {
    pub const ALL: [GameId; 8] =
        [GameId::Digits, GameId::Groups, GameId::Lexis, GameId::Pulse, GameId::Chrono, GameId::Dial, GameId::Verdict, GameId::Trivia];

    /// The name in `games-state.json` and after `--game`.
    pub fn id(self) -> &'static str {
        match self {
            GameId::Digits => "digits",
            GameId::Groups => "groups",
            GameId::Lexis => "lexis",
            GameId::Pulse => "pulse",
            GameId::Chrono => "chrono",
            GameId::Dial => "dial",
            GameId::Verdict => "verdict",
            GameId::Trivia => "trivia",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        let id = id.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|g| g.id() == id)
    }

    pub fn title(self) -> &'static str {
        match self {
            GameId::Digits => "Digits",
            GameId::Groups => "Groups",
            GameId::Lexis => "Lexis",
            GameId::Pulse => "Pulse",
            GameId::Chrono => "Chrono",
            GameId::Dial => "Dial",
            GameId::Verdict => "Verdict",
            GameId::Trivia => "Trivia",
        }
    }

    /// What the game asks, in a few words (the picker shows it until the game is finished).
    pub fn cue(self) -> &'static str {
        match self {
            GameId::Digits => "Six numbers, one target",
            GameId::Groups => "Sixteen words, four links",
            GameId::Lexis => "Five letters, six tries",
            GameId::Pulse => "Hold the last squares in mind",
            GameId::Chrono => "Five milestones, one timeline",
            GameId::Dial => "Three real numbers, one needle",
            GameId::Verdict => "Five duels, pick the winner",
            GameId::Trivia => "Three things worth knowing",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            GameId::Digits => Icon::Calculator,
            GameId::Groups => Icon::LayoutGrid,
            GameId::Lexis => Icon::Type,
            GameId::Pulse => Icon::Activity,
            GameId::Chrono => Icon::History,
            GameId::Dial => Icon::Gauge,
            GameId::Verdict => Icon::Scale,
            GameId::Trivia => Icon::Lightbulb,
        }
    }
}

/// What a milestone, a duel's side or a question is about: its small icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Topic {
    Science,
    Physics,
    Medicine,
    Technology,
    Energy,
    Space,
    Industry,
    Transport,
    Economy,
    History,
    World,
}

impl Topic {
    pub fn icon(self) -> Icon {
        match self {
            Topic::Science => Icon::FlaskConical,
            Topic::Physics => Icon::Atom,
            Topic::Medicine => Icon::HeartPulse,
            Topic::Technology => Icon::Cpu,
            Topic::Energy => Icon::Zap,
            Topic::Space => Icon::Rocket,
            Topic::Industry => Icon::Factory,
            Topic::Transport => Icon::Ship,
            Topic::Economy => Icon::Landmark,
            Topic::History => Icon::Scroll,
            Topic::World => Icon::Globe,
        }
    }

    /// The caps label over a question ("TECHNOLOGY").
    pub fn label(self) -> &'static str {
        match self {
            Topic::Science => "Science",
            Topic::Physics => "Physics",
            Topic::Medicine => "Medicine",
            Topic::Technology => "Technology",
            Topic::Energy => "Energy",
            Topic::Space => "Space",
            Topic::Industry => "Industry",
            Topic::Transport => "Transport",
            Topic::Economy => "Economics",
            Topic::History => "History",
            Topic::World => "Geography",
        }
    }
}

/// 1234567 as "1,234,567".
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_game_has_its_own_name_and_reads_back() {
        let mut ids: Vec<&str> = GameId::ALL.iter().map(|g| g.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 8);
        for g in GameId::ALL {
            assert_eq!(GameId::from_id(g.id()), Some(g));
            assert_eq!(GameId::from_id(&g.title().to_uppercase()), Some(g));
            assert!(!g.cue().is_empty() && g.cue().len() <= 30, "{}", g.cue());
        }
        assert_eq!(GameId::from_id("chess"), None);
        assert_eq!((grouped(0), grouped(999), grouped(1000), grouped(1234567)), ("0".into(), "999".into(), "1,000".into(), "1,234,567".into()));
    }
}
