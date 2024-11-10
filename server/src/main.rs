use std::{
    env::{
        self,
        consts::{ARCH, EXE_SUFFIX, OS},
    },
    fs::{self, set_permissions},
    io::{Cursor, Read},
    net::SocketAddr,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
};

use anyhow::{anyhow, Error};
use include_dir::{include_dir, Dir};
use indicatif::{ProgressBar, ProgressStyle};
use log::info;
use shuttle_runtime::{CustomError, Error as SError, Service};
use tempfile::TempDir;
use tokio::process::Command;
use tokio_stream::StreamExt;
use zip::ZipArchive;

pub const BUILD_DATA: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../build");
pub const SERVER_TS_DATA: &str = include_str!("../../server.ts");
pub const SOCKET_IO_TS_DATA: &str = include_str!("../../vite/socket.io.ts");
pub const BUN_REPO_BASE: &str = "https://github.com/oven-sh/bun";
pub const BUN_VERSION: &str = "1.1.34";

pub fn detect_platform() -> Result<String, Error> {
    let os = match OS {
        "linux" => Ok("linux"),
        "macos" => Ok("darwin"),
        "windows" => Ok("windows"),
        it => Err(anyhow!("Unsupported platform: {}", it)),
    }?;

    let arch = match ARCH {
        "x86_64" => Ok("x64"),
        "aarch64" => Ok("aarch64"),
        it => Err(anyhow!("Unsupported arch: {}", it)),
    }?;

    if arch == "aarch64" && os == "windows" {
        return Err(anyhow!("Unsupported OS/arch combo: windows & aarch64"));
    }

    Ok(format!("{}-{}", os, arch))
}

#[cfg(debug_assertions)]
pub fn is_release() -> bool {
    false
}

#[cfg(not(debug_assertions))]
pub fn is_release() -> bool {
    true
}

#[allow(dead_code)] // The TempDir is passed to avoid it going out of scope and being cleared
pub struct CliService(TempDir, PathBuf, PathBuf);

#[shuttle_runtime::async_trait]
impl Service for CliService {
    async fn bind(mut self, addr: SocketAddr) -> Result<(), SError> {
        let bun_path = self.1;
        let server_path = self.2;
        let release_val = if is_release() { 1 } else { 0 };

        info!("Bun ok: {}", bun_path.exists());
        info!("Server ok: {}", server_path.exists());

        info!("Starting server process...");

        info!(
            "=> {} {}",
            bun_path.to_str().unwrap(),
            server_path.to_str().unwrap()
        );

        info!("   Env: HOST = {}", addr.ip());
        info!("   Env: PORT = {}", addr.port());
        info!("   Env: RELEASE = {}", release_val);

        let mut child = Command::new(bun_path)
            .arg(server_path)
            .env("HOST", addr.ip().to_string())
            .env("PORT", addr.port().to_string())
            .env("RELEASE", release_val.to_string())
            .spawn()?;

        let status = child.wait().await?;

        info!("Exited with code: {}", status);

        Ok(())
    }
}

#[shuttle_runtime::main]
pub async fn main() -> Result<CliService, SError> {
    if env::var("RUST_LOG").is_err() {
        env::set_var("RUST_LOG", "info");
    }

    // pretty_env_logger::init();

    let dir = TempDir::new()?;
    let dir_path = dir.path();
    let platform = detect_platform()?;
    let folder = format!("bun-{}", platform);
    let archive_name = format!("{}.zip", folder);

    info!("Executing in {}", dir_path.to_str().unwrap());

    let archive_url = format!(
        "{}/releases/download/bun-v{}/{}",
        BUN_REPO_BASE, BUN_VERSION, archive_name
    );

    info!("Downloading Bun...");

    let style = ProgressStyle::default_bar()
        .progress_chars("=- ")
        .template("[{bar:40.cyan/blue}] {pos:>7}/{len:7} {msg}")
        .map_err(CustomError::new)?;

    let req = reqwest::get(archive_url).await.map_err(CustomError::new)?;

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

    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(CustomError::new)?;
    
    let mut exec_file = zip
        .by_name(&format!("{}/bun{}", folder, EXE_SUFFIX))
        .map_err(CustomError::new)?;
    
    let mut bun_bytes = Vec::new();
    let bun_path = dir_path.join(format!("bun{}", EXE_SUFFIX));

    exec_file.read_to_end(&mut bun_bytes)?;

    info!("Extracting build files...");

    let server_path = dir_path.join("server.ts");

    fs::write(&bun_path, bun_bytes)?;
    fs::write(&server_path, SERVER_TS_DATA)?;
    fs::create_dir_all(dir_path.join("vite"))?;
    fs::write(dir_path.join("vite/socket.io.ts"), SOCKET_IO_TS_DATA)?;
    BUILD_DATA.extract(dir_path.join("build"))?;

    if OS != "windows" {
        let mut perms = fs::metadata(&bun_path)?.permissions();

        perms.set_mode(755);
        set_permissions(&bun_path, perms)?;
    }

    Ok(CliService(dir, bun_path, server_path))
}
