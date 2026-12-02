//! Which commit this build is made from, for the updater (`src/update.rs`): LIVAE_COMMIT and LIVAE_BUILD (the number
//! of commits up to it, so it grows with every push to main). Set both to build a copy of the source without its
//! .git folder; with neither, the build is 0 and only a higher version number counts as an update.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // A shallow clone does not know how many commits there are.
    let shallow = git(&["rev-parse", "--is-shallow-repository"]).is_some_and(|s| s == "true");
    for (name, args) in [("LIVAE_COMMIT", ["rev-parse", "HEAD"].as_slice()), ("LIVAE_BUILD", ["rev-list", "--count", "HEAD"].as_slice())] {
        println!("cargo:rerun-if-env-changed={name}");
        let value = std::env::var(name).ok().filter(|v| !v.is_empty()).or_else(|| git(args).filter(|_| name == "LIVAE_COMMIT" || !shallow)).unwrap_or_default();
        println!("cargo:rustc-env={name}={value}");
    }
    // A new commit or checkout changes the reflog.
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]).filter(|p| std::path::Path::new(p).exists()) {
        println!("cargo:rerun-if-changed={log}");
    }
}
