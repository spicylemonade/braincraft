mod app;
mod bf_vm;
mod game_core;
mod protocol;
mod render;

use std::path::PathBuf;

use anyhow::Result;

fn main() -> Result<()> {
    let game_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("game.bf");

    if std::env::args()
        .skip(1)
        .any(|arg| arg == "--headless-smoke")
    {
        app::run_headless_smoke(&game_path)
    } else {
        app::run(game_path)
    }
}
