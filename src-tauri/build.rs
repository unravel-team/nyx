fn main() {
    // The Aptabase key comes from the environment (CI) or the gitignored ../.env (local builds).
    println!("cargo:rerun-if-env-changed=APTABASE_KEY");
    println!("cargo:rerun-if-changed=../.env");
    let dotenv = std::fs::read_to_string("../.env").unwrap_or_default();
    let key = std::env::var("APTABASE_KEY").ok().or_else(|| {
        dotenv.lines().find_map(|l| l.trim().strip_prefix("APTABASE_KEY=").map(|v| v.trim().trim_matches('"').to_string()))
    });
    if let Some(key) = key {
        println!("cargo:rustc-env=APTABASE_KEY={key}");
    }
    tauri_build::build()
}
