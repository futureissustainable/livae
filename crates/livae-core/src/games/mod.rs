//! The games behind the evening note. Four drills train judgment: Flaw (find the one wrong line), Dial (a range and
//! how sure), Verdict (which version is stronger, and why) and Digits (numbers on a live call). Three of them make the
//! day's `Daily Sharp`, dealt from the date alone, so the Mac and the PC serve the same one without any network;
//! `sharp` deals them, scores them and keeps count of how often a "95% sure" was right. Five older games (Groups,
//! Lexis, Pulse, Chrono, Trivia) are kept for fun at the end of `All drills`.
//!
//! Each game is a small engine here (rules, scoring, its pack of puzzles); `view` lays everything out once for both
//! apps, which only draw it and pass the clicks and keys on. What was played is kept in `games-state.json` (`state`),
//! never in the journal file.

pub mod dial;
pub mod digits;
pub mod flaw;
pub mod groups;
pub mod lexis;
pub mod pulse;
mod packs;
mod rng;
pub mod sharp;
pub mod state;
pub mod timeline;
pub mod trivia;
pub mod verdict;
pub mod view;

pub use rng::{day_index, deal, rotation, seed, Rng};

use crate::icons::Icon;

/// The four drills, then the archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GameId {
    Flaw,
    Dial,
    Verdict,
    Digits,
    Groups,
    Lexis,
    Pulse,
    Chrono,
    Trivia,
}

impl GameId {
    pub const DRILLS: [GameId; 4] = [GameId::Flaw, GameId::Dial, GameId::Verdict, GameId::Digits];
    pub const ARCHIVE: [GameId; 5] = [GameId::Groups, GameId::Lexis, GameId::Pulse, GameId::Chrono, GameId::Trivia];

    /// The name in `games-state.json` and after `--game`.
    pub fn id(self) -> &'static str {
        match self {
            GameId::Flaw => "flaw",
            GameId::Dial => "dial",
            GameId::Verdict => "verdict",
            GameId::Digits => "digits",
            GameId::Groups => "groups",
            GameId::Lexis => "lexis",
            GameId::Pulse => "pulse",
            GameId::Chrono => "chrono",
            GameId::Trivia => "trivia",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        let id = id.trim().to_ascii_lowercase();
        Self::DRILLS.into_iter().chain(Self::ARCHIVE).find(|g| g.id() == id)
    }

    pub fn title(self) -> &'static str {
        match self {
            GameId::Flaw => "Flaw",
            GameId::Dial => "Dial",
            GameId::Verdict => "Verdict",
            GameId::Digits => "Digits",
            GameId::Groups => "Groups",
            GameId::Lexis => "Lexis",
            GameId::Pulse => "Pulse",
            GameId::Chrono => "Chrono",
            GameId::Trivia => "Trivia",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            GameId::Flaw => Icon::ScanSearch,
            GameId::Dial => Icon::Gauge,
            GameId::Verdict => Icon::Scale,
            GameId::Digits => Icon::Calculator,
            GameId::Groups => Icon::LayoutGrid,
            GameId::Lexis => Icon::Type,
            GameId::Pulse => Icon::Activity,
            GameId::Chrono => Icon::History,
            GameId::Trivia => Icon::Lightbulb,
        }
    }
}

/// What a milestone or a question is about: its small icon.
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
        let all: Vec<GameId> = GameId::DRILLS.into_iter().chain(GameId::ARCHIVE).collect();
        let ids: std::collections::HashSet<&str> = all.iter().map(|g| g.id()).collect();
        assert_eq!(ids.len(), 9);
        for g in all {
            assert_eq!(GameId::from_id(g.id()), Some(g));
            assert_eq!(GameId::from_id(&g.title().to_uppercase()), Some(g));
        }
        assert_eq!(GameId::from_id("chess"), None);
        assert_eq!((grouped(0), grouped(999), grouped(1000), grouped(1234567)), ("0".into(), "999".into(), "1,000".into(), "1,234,567".into()));
    }
}
