//! The installed apps the launcher can open, and how often each was opened (for ranking).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::config::support_dir;

/// How often the list of running apps has changed since `watch_list` (macOS says so, see `breaks::observe`).
static LIST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WATCHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The list of running apps is being watched from now on.
pub fn watch_list() {
    WATCHED.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// An app started or quit.
pub fn list_changed() {
    LIST.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if std::env::var_os("LIVAE_DEBUG").is_some() {
        eprintln!("running apps changed");
    }
}

/// What `any_running` found last, and for which state of the list.
#[derive(Default)]
pub struct Running {
    /// Each app by its process number: its answer, and whether it was asked twice (then the answer stays).
    seen: HashMap<i32, (bool, bool)>,
    /// The list's change count the answer is good for; None: look again.
    at: Option<u64>,
    any: bool,
}

/// True when a running app is one that `is` names, given its process number, bundle id and name. The apps are
/// looked through again only after one started or quit; before, a breaks tick asked LaunchServices for the id and
/// the name of every running app (two blocking round trips each) every 5 s. A new app is asked on two calls in a
/// row (an app may name itself a moment after it starts), then not again while it runs; one with no name yet is
/// asked until it has one.
pub fn any_running(running: &std::cell::RefCell<Running>, is: impl Fn(i32, Option<&str>, Option<&str>) -> bool) -> bool {
    use std::sync::atomic::Ordering;
    let mut running = running.borrow_mut();
    let list = LIST.load(Ordering::SeqCst);
    if WATCHED.load(Ordering::SeqCst) && running.at == Some(list) {
        return running.any;
    }
    let mut now = HashMap::with_capacity(running.seen.len());
    let (mut any, mut settled, mut listed, mut asked) = (false, true, 0, 0);
    for app in objc2_app_kit::NSWorkspace::sharedWorkspace().runningApplications().iter() {
        let pid = app.processIdentifier();
        listed += 1;
        let hit = match running.seen.get(&pid) {
            Some(&(hit, true)) => {
                now.insert(pid, (hit, true));
                hit
            }
            before => {
                asked += 1;
                let (id, name) = (app.bundleIdentifier().map(|s| s.to_string()), app.localizedName().map(|s| s.to_string()));
                let hit = is(pid, id.as_deref(), name.as_deref());
                // The second look settles it, once it has a name (a process outside a bundle never has an id).
                let twice = before.is_some() && name.is_some();
                settled &= twice;
                if pid >= 0 {
                    now.insert(pid, (hit, twice));
                }
                hit
            }
        };
        any |= hit;
    }
    if std::env::var_os("LIVAE_DEBUG").is_some() {
        eprintln!("running apps: {listed} listed, {asked} asked, found {any}");
    }
    *running = Running { seen: now, at: settled.then_some(list), any };
    any
}

pub struct App {
    pub name: String,
    /// The app bundle (for a System Settings pane: System Settings itself, for its icon and Show in Finder).
    pub path: PathBuf,
    /// A System Settings pane: the URL that opens it, the kind shown beside it, and hidden search words.
    pub url: Option<String>,
    pub detail: &'static str,
    pub keywords: &'static str,
}

/// Every `.app` in the usual folders and one level of subfolders (e.g. `/Applications/Adobe Photoshop 2025/`),
/// one per name (the first folder wins), sorted by name.
pub fn scan() -> Vec<App> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let roots = [
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
        PathBuf::from("/System/Applications/Utilities"),
        PathBuf::from("/System/Library/CoreServices/Applications"),
        home.join("Applications"),
    ];
    let mut out: Vec<App> = Vec::new();
    let push = |path: PathBuf, out: &mut Vec<App>| {
        let Some(name) = path.file_stem().and_then(|s| s.to_str()) else { return };
        if name.starts_with('.') {
            return; // hidden helpers such as .Karabiner-VirtualHIDDevice-Manager
        }
        if !out.iter().any(|a| a.name == name) {
            out.push(App { name: name.to_string(), path, url: None, detail: "", keywords: "" });
        }
    };
    let is_app = |p: &Path| p.extension().is_some_and(|e| e == "app");
    for root in roots {
        let Ok(dir) = std::fs::read_dir(&root) else { continue };
        for entry in dir.flatten() {
            let path = entry.path();
            if is_app(&path) {
                push(path, &mut out);
            } else if path.is_dir() && !path.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))
                && let Ok(sub) = std::fs::read_dir(&path) {
                    for e in sub.flatten() {
                        if is_app(&e.path()) {
                            push(e.path(), &mut out);
                        }
                    }
                }
        }
    }
    push(PathBuf::from("/System/Library/CoreServices/Finder.app"), &mut out);
    // System Settings panes (livae-core's table), after the apps so an app with the same name wins.
    let settings = PathBuf::from("/System/Applications/System Settings.app");
    for it in livae_core::system_settings::MACOS {
        if !out.iter().any(|a| a.name.eq_ignore_ascii_case(it.name)) {
            out.push(App { name: it.name.to_string(), path: settings.clone(), url: Some(it.mac_url()), detail: it.detail, keywords: it.keywords });
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

/// Open counts per item key (app name or file path), kept in `usage.tsv` as "count<TAB>key" lines.
pub struct Usage {
    counts: HashMap<String, u32>,
}

impl Usage {
    pub fn load() -> Self {
        let counts = std::fs::read_to_string(support_dir().join("usage.tsv"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once('\t').and_then(|(n, k)| Some((k.to_string(), n.parse().ok()?))))
            .collect();
        Self { counts }
    }

    /// Ranking bonus: frequent items win close matches, without burying a better text match.
    pub fn boost(&self, key: &str) -> u32 {
        self.counts.get(key).map_or(0, |&n| 30 * (n.min(20)))
    }

    pub fn bump(&mut self, key: &str) {
        *self.counts.entry(key.to_string()).or_default() += 1;
        if crate::app::test_mode() {
            return;
        }
        let mut lines: Vec<_> = self.counts.iter().collect();
        lines.sort_by(|a, b| b.1.cmp(a.1));
        let text: String = lines.iter().take(500).map(|(k, n)| format!("{n}\t{k}\n")).collect();
        let _ = std::fs::write(support_dir().join("usage.tsv"), text);
    }
}

/// Seed ranking from macOS's own record of when each app was last opened (Spotlight's kMDItemLastUsedDate),
/// so a fresh install already ranks the apps you use. Blocking: call it off the main thread.
pub fn recent_scores(apps: Vec<(String, PathBuf)>, out: std::sync::Arc<std::sync::Mutex<HashMap<String, u32>>>) {
    {
        let Ok(o) = std::process::Command::new("/usr/bin/mdls").arg("-name").arg("kMDItemLastUsedDate").arg("-raw").args(apps.iter().map(|(_, p)| p)).output() else {
            return;
        };
        let text = String::from_utf8_lossy(&o.stdout).to_string();
        // -raw prints the values separated by NUL; "(null)" when never used.
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        let mut scores = HashMap::new();
        for ((name, _), value) in apps.iter().zip(text.split('\0')) {
            let Some(day) = value.get(0..10) else { continue };
            let parts: Vec<i64> = day.split('-').filter_map(|p| p.parse().ok()).collect();
            if parts.len() != 3 {
                continue;
            }
            // Days since 1970 for a calendar date (civil-from-days inverse).
            let (y, m, d) = (parts[0] - if parts[1] <= 2 { 1 } else { 0 }, parts[1], parts[2]);
            let era = y.div_euclid(400);
            let yoe = y - era * 400;
            let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
            let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
            let days = era * 146_097 + doe - 719_468;
            let age = (now / 86_400 - days).max(0);
            let score = match age {
                0..=2 => 160,
                3..=7 => 120,
                8..=30 => 70,
                31..=180 => 25,
                _ => 0,
            };
            if score > 0 {
                scores.insert(name.clone(), score);
            }
        }
        if let Ok(mut r) = out.lock() {
            *r = scores;
        }
    }
}
