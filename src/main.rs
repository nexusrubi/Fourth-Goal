#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
    if let Err(e) = fourthgoal::desktop() { eprintln!("{e}"); std::process::exit(1); }
}
