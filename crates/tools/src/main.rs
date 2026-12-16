use onecord_core::discovery::{discover_phoenix_installs, sha256_file};
use onecord_core::hooks::PhoenixAnchors;
use onecord_core::pattern::find_ascii_anchor;
use std::fs;
use std::path::PathBuf;

fn main() {
    let target = std::env::args().nth(1).map(PathBuf::from)
        .or_else(|| discover_phoenix_installs(None).into_iter().next().map(|i| i.real_discord_exe().to_path_buf()));
    let Some(target) = target else {
        eprintln!("Использование: onecord-tools <путь_к_Discord.exe>");
        std::process::exit(1);
    };
    println!("Файл: {}", target.display());
    if let Ok(hash) = sha256_file(&target) { println!("SHA-256: {hash}"); }
    if let Ok(bytes) = fs::read(&target) {
        for anchor in [
            PhoenixAnchors::GATEWAY_EVENT_DELETE,
            PhoenixAnchors::GATEWAY_EVENT_UPDATE,
            PhoenixAnchors::GATEWAY_EVENT_READY,
            PhoenixAnchors::HTTP_TRANSPORT_SYMBOL_HINT,
            PhoenixAnchors::GPUI_SETTINGS_SECTION_HINT,
        ] {
            match find_ascii_anchor(&bytes, anchor) {
                Some(off) => println!("  [{anchor}] -> НАЙДЕН (0x{off:X})"),
                None => println!("  [{anchor}] -> не найден"),
            }
        }
    }
}
