#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod common;

fn main() {
    common::launch_app(
        "video-studio-app",
        "Video Studio",
        "https://video-stars-bot.mamkincase-worker.workers.dev/app?platform=desktop",
        47822,
    );
}
