//! Which commit this is made from, for the log.
fn main() {
    let git = |a: &[&str]| std::process::Command::new("git").args(a).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let id = git(&["rev-parse", "--short", "HEAD"]).unwrap_or("unknown".into());
    println!("cargo:rustc-env=MARGINS_COMMIT={id}");
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo:rerun-if-changed={log}");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
