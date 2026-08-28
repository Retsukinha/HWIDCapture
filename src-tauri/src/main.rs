#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    hwid_capture_lib::run();
}
