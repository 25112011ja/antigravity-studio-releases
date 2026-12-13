#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod common;

fn main() {
    common::launch_app(
        "Qwen Uncensored · Antigravity",
        "https://uncensored-models-bot.mamkincase-worker.workers.dev/app?platform=desktop",
    );
}
