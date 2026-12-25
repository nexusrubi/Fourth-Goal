#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
/// Asks laptops with two graphics chips for the fast one: both makers look for these names in the program itself.
#[cfg(windows)] mod fast {
    #[no_mangle] #[used] pub static NvOptimusEnablement: u32 = 1;
    #[no_mangle] #[used] pub static AmdPowerXpressRequestHighPerformance: u32 = 1;
    #[used] #[link_section = ".drectve"] static A: [u8; 85] = *b" -export:NvOptimusEnablement,data -export:AmdPowerXpressRequestHighPerformance,data  ";
}
fn main() {
    // Tries out how clips are packed, and nothing else.
    if let Ok(p) = std::env::var("FG_PACK") { match fourthgoal::clip::trial(180) { Ok((b, fast)) => { println!("{fast:.0} pictures a second, {} bytes", b.len()); std::fs::write(p, b).unwrap(); return; } Err(e) => { eprintln!("{e}"); std::process::exit(1); } } }
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
    if let Err(e) = fourthgoal::desktop() { eprintln!("{e}"); std::process::exit(1); }
}
