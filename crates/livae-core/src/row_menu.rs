//! The right-click menu of a search result: which actions a row offers, in order, with each system's own words.

use std::path::Path;

use crate::settings::Platform;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Open,
    RunAsAdmin,
    /// Show the item selected in Explorer or Finder.
    Reveal,
    CopyPath,
    /// Windows: open Settings at Installed apps (Livae never runs an uninstaller itself).
    Uninstall,
    /// To the Recycle Bin or the Trash, where it can be put back.
    Trash,
}

impl Action {
    pub const ALL: [Action; 6] = [Action::Open, Action::RunAsAdmin, Action::Reveal, Action::CopyPath, Action::Uninstall, Action::Trash];

    pub fn label(self, platform: Platform) -> &'static str {
        match (self, platform) {
            (Action::Open, _) => "Open",
            (Action::RunAsAdmin, _) => "Run as administrator",
            (Action::Reveal, Platform::Windows) => "Open file location",
            (Action::Reveal, Platform::Mac) => "Show in Finder",
            (Action::CopyPath, Platform::Windows) => "Copy path",
            (Action::CopyPath, Platform::Mac) => "Copy Path",
            (Action::Uninstall, _) => "Uninstall",
            (Action::Trash, Platform::Windows) => "Delete",
            (Action::Trash, Platform::Mac) => "Move to Trash",
        }
    }

    /// A small number for a menu item's id or tag, and back.
    pub fn id(self) -> u32 {
        Action::ALL.iter().position(|a| *a == self).unwrap_or(0) as u32
    }

    pub fn from_id(id: u32) -> Option<Action> {
        Action::ALL.get(id as usize).copied()
    }
}

/// What was right-clicked.
#[derive(Clone, Copy, Debug)]
pub enum Row<'a> {
    /// An installed app: its Start menu shortcut or its `.app` bundle. `file` is None for an app known only by its
    /// "All apps" entry (Store apps such as Terminal); `elevates` says whether Windows offers to run that one as
    /// administrator.
    App { file: Option<&'a Path>, elevates: bool },
    /// A Settings page (`program` false) or a system tool run by name (`program` true, Windows).
    System { program: bool },
    File { path: &'a Path, dir: bool },
}

/// The actions for `row`, in menu order. Empty: the row has no menu.
pub fn actions(row: Row, platform: Platform) -> Vec<Action> {
    use Action::*;
    match (platform, row) {
        (Platform::Windows, Row::App { file: Some(f), .. }) => {
            // Web links (.url) and ClickOnce apps (.appref-ms) have nothing to elevate.
            let elevates = ext(f) == "lnk";
            let mut v = vec![Open];
            if elevates {
                v.push(RunAsAdmin);
            }
            v.extend([Reveal, CopyPath, Uninstall]);
            v
        }
        (Platform::Windows, Row::App { file: None, elevates }) => {
            if elevates { vec![Open, RunAsAdmin, Uninstall] } else { vec![Open, Uninstall] }
        }
        (Platform::Windows, Row::System { program }) => {
            if program { vec![Open, RunAsAdmin] } else { vec![Open] }
        }
        (Platform::Windows, Row::File { path, dir }) => {
            let mut v = vec![Open];
            if !dir && runs_elevated(path) {
                v.push(RunAsAdmin);
            }
            v.extend([Reveal, CopyPath, Trash]);
            v
        }
        (Platform::Mac, Row::App { file: Some(_), .. }) => vec![Open, Reveal, CopyPath, Trash],
        (Platform::Mac, Row::App { file: None, .. }) => vec![Open],
        // A System Settings pane: "Show in Finder" shows System Settings, as before.
        (Platform::Mac, Row::System { .. }) => vec![Open, Reveal],
        (Platform::Mac, Row::File { .. }) => vec![Open, Reveal, CopyPath, Trash],
    }
}

/// Files Windows can run as administrator: programs, batch files, installers and PowerShell scripts.
pub fn runs_elevated(path: &Path) -> bool {
    matches!(ext(path).as_str(), "exe" | "bat" | "cmd" | "msi" | "ps1")
}

fn ext(p: &Path) -> String {
    p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;

    #[test]
    fn windows_apps() {
        let lnk = Path::new(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Code.lnk");
        let url = Path::new(r"C:\Users\god\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Docs.url");
        assert_eq!(actions(Row::App { file: Some(lnk), elevates: false }, Platform::Windows), [Open, RunAsAdmin, Reveal, CopyPath, Uninstall]);
        assert_eq!(actions(Row::App { file: Some(url), elevates: false }, Platform::Windows), [Open, Reveal, CopyPath, Uninstall]);
        // Terminal is a Store app that Windows lets run as administrator; most Store apps are not.
        assert_eq!(actions(Row::App { file: None, elevates: true }, Platform::Windows), [Open, RunAsAdmin, Uninstall]);
        assert_eq!(actions(Row::App { file: None, elevates: false }, Platform::Windows), [Open, Uninstall]);
        assert_eq!(actions(Row::System { program: false }, Platform::Windows), [Open]);
    }

    #[test]
    fn windows_files() {
        let f = |p: &'static str, dir| actions(Row::File { path: Path::new(p), dir }, Platform::Windows);
        assert_eq!(f(r"C:\x\setup.MSI", false), [Open, RunAsAdmin, Reveal, CopyPath, Trash]);
        assert_eq!(f(r"C:\x\fix.ps1", false), [Open, RunAsAdmin, Reveal, CopyPath, Trash]);
        assert_eq!(f(r"C:\x\notes.txt", false), [Open, Reveal, CopyPath, Trash]);
        assert_eq!(f(r"C:\x\tools.exe", true), [Open, Reveal, CopyPath, Trash]);
    }

    #[test]
    fn mac_rows() {
        let app = Path::new("/Applications/Safari.app");
        assert_eq!(actions(Row::App { file: Some(app), elevates: false }, Platform::Mac), [Open, Reveal, CopyPath, Trash]);
        assert_eq!(actions(Row::File { path: Path::new("/Users/m/a.pdf"), dir: false }, Platform::Mac), [Open, Reveal, CopyPath, Trash]);
    }
}
