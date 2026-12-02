mod shell;

use std::{fs, path::Path, process::Command};

fn sh(program: &str, args: &[&str]) -> anyhow::Result<()> {
    let status = Command::new(program).args(args).status()?;
    anyhow::ensure!(status.success(), "{program} failed with {status}");
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    fs::create_dir_all("dist/pkg")?;

    sh(
        "cargo",
        &[
            "build",
            "-p",
            "site",
            "--target",
            "wasm32-unknown-unknown",
            "--release",
        ],
    )?;

    sh(
        "wasm-bindgen",
        &[
            "--target",
            "web",
            "--no-typescript",
            "--out-dir",
            "dist/pkg",
            "target/wasm32-unknown-unknown/release/site.wasm",
        ],
    )?;

    fs::write("dist/index.html", shell::index_html())?;
    fs::write("dist/404.html", shell::index_html())?;
    copy_dir(Path::new("public"), Path::new("dist"))?;

    Ok(())
}
