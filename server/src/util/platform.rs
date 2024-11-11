use anyhow::{anyhow, Result};
use std::env::consts::{ARCH, OS};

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
