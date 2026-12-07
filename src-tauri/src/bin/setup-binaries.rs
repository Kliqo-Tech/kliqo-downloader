use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let target = std::env::args()
        .nth(1)
        .ok_or("informe o target Rust nativo")?;
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
    tauri::async_runtime::block_on(kliqo_downloader_lib::prepare_sidecars(&target, &directory))
}
