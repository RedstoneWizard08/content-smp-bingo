use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use log::info;
use std::{
    env::consts::{EXE_SUFFIX, OS},
    fs,
    io::{Cursor, Read},
    os::unix::fs::PermissionsExt,
    path::PathBuf,
};
use tokio_stream::StreamExt;
use zip::ZipArchive;

use crate::util::detect_platform;

pub const BUN_REPO_BASE: &str = "https://github.com/oven-sh/bun";
pub const BUN_VERSION: &str = "1.1.34";

pub async fn get_bun(dir_path: &PathBuf) -> Result<PathBuf> {
    let platform = detect_platform()?;
    let folder = format!("bun-{}", platform);
    let archive_name = format!("{}.zip", folder);

    let archive_url = format!(
        "{}/releases/download/bun-v{}/{}",
        BUN_REPO_BASE, BUN_VERSION, archive_name
    );

    info!("Downloading Bun...");

    let style = ProgressStyle::default_bar()
        .progress_chars("=- ")
        .template("[{bar:40.cyan/blue}] {pos:>7}/{len:7} {msg}")?;

    let req = reqwest::get(archive_url).await?;

    let pb = match req.content_length() {
        Some(it) => ProgressBar::new(it),
        None => ProgressBar::new_spinner(),
    }
    .with_style(style);

    pb.set_message(format!("Downloading Bun v{} for {}", BUN_VERSION, platform));

    let mut bytes = Vec::new();
    let mut stream = req.bytes_stream();

    while let Some(Ok(chunk)) = stream.next().await {
        pb.inc(chunk.len() as u64);
        bytes.extend(chunk);
    }

    pb.finish_and_clear();

    info!("Extracting Bun executable...");

    let mut zip = ZipArchive::new(Cursor::new(bytes))?;
    let mut exec_file = zip.by_name(&format!("{}/bun{}", folder, EXE_SUFFIX))?;
    let mut bun_bytes = Vec::new();
    let bun_path = dir_path.join(format!("bun{}", EXE_SUFFIX));

    exec_file.read_to_end(&mut bun_bytes)?;

    fs::write(&bun_path, bun_bytes)?;

    if OS != "windows" {
        let mut perms = fs::metadata(&bun_path)?.permissions();

        perms.set_mode(755);
        fs::set_permissions(&bun_path, perms)?;
    }

    Ok(bun_path)
}
