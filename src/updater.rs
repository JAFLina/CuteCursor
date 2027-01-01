use anyhow::{Context, Result, ensure};
use semver::Version;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, os::windows::process::CommandExt, process::Command};

fn fetch(url: &str, limit: usize) -> Result<Vec<u8>> {
    let curl = std::path::PathBuf::from(std::env::var_os("SystemRoot").context("Windows")?)
        .join("System32/curl.exe");
    let r = Command::new(curl)
        .creation_flags(0x08000000)
        .args([
            "--disable",
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            if limit == 524288 { "12" } else { "120" },
            "--max-filesize",
            &limit.to_string(),
            "-A",
            "CuteCursor",
            url,
        ])
        .output()?;
    ensure!(
        r.status.success() && r.stdout.len() <= limit,
        "GitHub · {}",
        String::from_utf8_lossy(&r.stderr)
    );
    Ok(r.stdout)
}
pub fn latest() -> Result<Option<Version>> {
    let data: serde_json::Value = serde_json::from_slice(&fetch(
        "https://api.github.com/repos/JAFLina/CuteCursor/releases/latest",
        524288,
    )?)?;
    newer_release(&data)
}
fn newer_release(data: &serde_json::Value) -> Result<Option<Version>> {
    let v = Version::parse(
        data["tag_name"]
            .as_str()
            .and_then(|s| s.strip_prefix('v'))
            .context("GitHub tag")?,
    )?;
    if !v.pre.is_empty()
        || v <= Version::parse(env!("CARGO_PKG_VERSION"))?
        || data["draft"] == true
        || data["prerelease"] == true
    {
        return Ok(None);
    }
    for required in ["CuteCursor.exe", "SHA256.txt"] {
        ensure!(
            data["assets"].as_array().is_some_and(|files| files
                .iter()
                .any(|a| a["name"] == required && a["state"] == "uploaded")),
            "GitHub: {required}"
        );
    }
    Ok(Some(v))
}
fn verify(bytes: &[u8], manifest: &[u8]) -> Result<()> {
    let expected = format!("{:x}  CuteCursor.exe", Sha256::digest(bytes));
    ensure!(
        bytes.starts_with(b"MZ")
            && std::str::from_utf8(manifest)?
                .lines()
                .any(|line| line == expected),
        "SHA-256"
    );
    Ok(())
}
pub fn install(v: Version) -> Result<std::path::PathBuf> {
    let base = format!("https://github.com/JAFLina/CuteCursor/releases/download/v{v}");
    let manifest = fetch(&format!("{base}/SHA256.txt"), 16384)?;
    let bytes = fetch(&format!("{base}/CuteCursor.exe"), 67108864)?;
    let exe = std::env::current_exe()?;
    replace(&exe, &bytes, &manifest)?;
    Ok(exe)
}
fn replace(exe: &std::path::Path, bytes: &[u8], manifest: &[u8]) -> Result<()> {
    verify(bytes, manifest)?;
    let tmp = exe.with_extension(format!("{}.new", std::process::id()));
    let backup = exe.with_extension("previous.exe");
    let mut file = fs::File::create_new(&tmp)?;
    let result = (|| -> Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        verify(&fs::read(&tmp)?, manifest)?;
        fs::rename(exe, &backup)?;
        if let Err(e) = fs::rename(&tmp, exe) {
            fs::rename(&backup, exe)?;
            return Err(e.into());
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
#[test]
fn check_digest() {
    let b = b"MZExample";
    let good = format!("{:x}  CuteCursor.exe\n", Sha256::digest(b));
    assert!(verify(b, good.as_bytes()).is_ok());
    assert!(verify(b"MZOther", good.as_bytes()).is_err());
    assert!(verify(b, good.replace(".exe", ".zip").as_bytes()).is_err());
}
#[test]
fn offer_only_complete_newer_release() {
    let mut release = serde_json::json!({"tag_name":"v999.0.0","assets":[{"name":"CuteCursor.exe","state":"uploaded"},{"name":"SHA256.txt","state":"uploaded"}]});
    assert!(newer_release(&release).unwrap().is_some());
    release["prerelease"] = true.into();
    assert!(newer_release(&release).unwrap().is_none());
    release["prerelease"] = false.into();
    release["assets"][0]["state"] = "starter".into();
    assert!(newer_release(&release).is_err());
    for tag in [
        format!("v{}", env!("CARGO_PKG_VERSION")),
        "v1.3.0".into(),
        "v999.0.0-beta.1".into(),
    ] {
        release["tag_name"] = tag.into();
        assert!(newer_release(&release).unwrap().is_none());
    }
}
#[test]
fn replace_and_launch() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("CuteCursor-restart-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let exe = dir.join("CuteCursor.exe");
    fs::write(&exe, b"old")?;
    let bytes = fs::read(std::env::current_exe()?)?;
    assert!(replace(&exe, &bytes, b"bad").is_err());
    assert_eq!(fs::read(&exe)?, b"old");
    let manifest = format!("{:x}  CuteCursor.exe", Sha256::digest(&bytes));
    replace(&exe, &bytes, manifest.as_bytes())?;
    assert_eq!(fs::read(exe.with_extension("previous.exe"))?, b"old");
    let child = Command::new(&exe).arg("--list").output()?;
    assert!(
        child.status.success()
            && String::from_utf8_lossy(&child.stdout).contains("replace_and_launch")
    );
    fs::remove_file(exe.with_extension("previous.exe"))?;
    fs::remove_file(exe)?;
    fs::remove_dir(dir)?;
    Ok(())
}
