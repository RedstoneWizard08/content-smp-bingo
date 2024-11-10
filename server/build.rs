use std::env::consts::{ARCH, OS};

// use std::{env::{consts::{ARCH, EXE_SUFFIX, OS}, current_dir}, fs::{self, set_permissions}, io::{Cursor, Read}, os::unix::fs::PermissionsExt, process::Command};
use anyhow::{Result, anyhow};
// use indicatif::{ProgressStyle, ProgressBar};
// use tempfile::TempDir;
// use tokio_stream::StreamExt;
// use zip::ZipArchive;

pub const BUN_REPO_BASE: &str = "https://github.com/oven-sh/bun";
pub const BUN_VERSION: &str = "1.1.34";

pub fn detect_platform() -> Result<String> {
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

#[tokio::main]
async fn main() -> Result<()> {
    // println!("cargo:rerun-if-changed=NULL");

    // let dir = TempDir::new()?;
    // let dir_path = dir.path();
    // let platform = detect_platform()?;
    // let folder = format!("bun-{}", platform);
    // let archive_name = format!("{}.zip", folder);
    // let build_path = current_dir()?.join("..").join("build");

    // if !build_path.exists() {
    //     fs::create_dir_all(build_path)?;
    // }

    // println!("cargo::warning=Executing in {}", dir_path.to_str().unwrap());

    // let archive_url = format!(
    //     "{}/releases/download/bun-v{}/{}",
    //     BUN_REPO_BASE, BUN_VERSION, archive_name
    // );

    // println!("cargo::warning=Downloading Bun...");

    // let style = ProgressStyle::default_bar()
    //     .progress_chars("=- ")
    //     .template("[{bar:40.cyan/blue}] {pos:>7}/{len:7} {msg}")?;

    // let req = reqwest::get(archive_url).await?;

    // let pb = match req.content_length() {
    //     Some(it) => ProgressBar::new(it),
    //     None => ProgressBar::new_spinner(),
    // }
    // .with_style(style);

    // pb.set_message(format!("Downloading Bun v{} for {}", BUN_VERSION, platform));

    // let mut bytes = Vec::new();
    // let mut stream = req.bytes_stream();

    // while let Some(Ok(chunk)) = stream.next().await {
    //     pb.inc(chunk.len() as u64);
    //     bytes.extend(chunk);
    // }

    // pb.finish_and_clear();

    // println!("cargo::warning=Extracting Bun executable...");

    // let mut zip = ZipArchive::new(Cursor::new(bytes))?;
    
    // let mut exec_file = zip
    //     .by_name(&format!("{}/bun{}", folder, EXE_SUFFIX))?;
    
    // let mut bun_bytes = Vec::new();
    // let bun_path = dir_path.join(format!("bun{}", EXE_SUFFIX));

    // exec_file.read_to_end(&mut bun_bytes)?;

    // fs::write(&bun_path, bun_bytes)?;

    // if OS != "windows" {
    //     let mut perms = fs::metadata(&bun_path)?.permissions();

    //     perms.set_mode(755);
    //     set_permissions(&bun_path, perms)?;
    // }

    // println!("cargo::warning=Installing node_modules...");

    // Command::new(&bun_path)
    //     .arg("install")
    //     .current_dir(current_dir()?.join(".."))
    //     .spawn()?
    //     .wait()?;

    // println!("cargo::warning=Running build...");

    // Command::new(&bun_path)
    //     .arg("vite")
    //     .arg("build")
    //     .current_dir(current_dir()?.join(".."))
    //     .spawn()?
    //     .wait()?;

    // println!("cargo::warning=Running postprocess...");

    // Command::new(&bun_path)
    //     .arg("postprocess.ts")
    //     .current_dir(current_dir()?.join(".."))
    //     .spawn()?
    //     .wait()?;

    Ok(())
}
