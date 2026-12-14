#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod common;

fn main() {
    common::launch_app(
        "amazon-ergo-app",
        "AmazonErgo",
        "https://uncensored-models-bot.mamkincase-worker.workers.dev/app?platform=desktop",
        47821,
    );
}
