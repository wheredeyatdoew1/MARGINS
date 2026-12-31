//! Which commit this is made from, for the log; and the recordings, which lie with the engine.
fn main() {
    let git = |a: &[&str]| std::process::Command::new("git").args(a).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let id = git(&["rev-parse", "--short", "HEAD"]).unwrap_or("unknown".into());
    println!("cargo:rustc-env=MARGINS_COMMIT={id}");
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo:rerun-if-changed={log}");
    }
    println!("cargo:rerun-if-changed=build.rs");
    // (Without them the game is made all the same, and says nothing.)
    let folder = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../sounds/margins");
    println!("cargo:rerun-if-changed={}", folder.display());
    for name in ["steps", "outdoors", "hits", "slides", "click", "room"] {
        let from = folder.join(name).with_extension("wav");
        let to = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join(name).with_extension("rs");
        let text = if from.is_file() {
            println!("cargo:rerun-if-changed={}", from.display());
            format!("Some(include_bytes!({:?}))", from.canonicalize().unwrap().display().to_string())
        } else {
            println!("cargo:warning=no {}: the game will be quiet", from.display());
            "None".into()
        };
        std::fs::write(to, text).unwrap();
    }
}
