use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use winreg::{RegKey, RegValue, enums::*, types::ToRegValue};
pub const KEYS: [&str; 17] = [
    "Arrow",
    "Help",
    "AppStarting",
    "Wait",
    "Crosshair",
    "IBeam",
    "NWPen",
    "No",
    "SizeNS",
    "SizeWE",
    "SizeNWSE",
    "SizeNESW",
    "SizeAll",
    "UpArrow",
    "Hand",
    "Pin",
    "Person",
];
pub fn root() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join(format!("cute-live-{}", std::process::id()));
    }
    directories::BaseDirs::new()
        .unwrap()
        .data_local_dir()
        .join("CuteCursorData")
}
pub fn save(path: &Path, b: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, b)?;
    fs::rename(tmp, path)?;
    Ok(())
}
fn user() -> RegKey {
    RegKey::predef(HKEY_CURRENT_USER)
}
fn key() -> Result<RegKey> {
    Ok(user().open_subkey(r"Control Panel\Cursors")?)
}
pub fn matches_cursor(role: usize, path: &Path) -> bool {
    key()
        .and_then(|k| Ok(k.get_value::<String, _>(KEYS[role])?))
        .is_ok_and(|s| Path::new(&s) == path)
}
pub fn status() -> String {
    key().and_then(|k| Ok(k.get_value("")?)).unwrap_or_default()
}
pub fn startup(on: bool) -> Result<()> {
    let (k, _) = user().create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    if on {
        k.set_value(
            "CuteCursor",
            &format!("\"{}\" --tray", std::env::current_exe()?.display()),
        )?
    } else {
        delete(&k, "CuteCursor")?
    }
    Ok(())
}
pub fn autorun() -> bool {
    user()
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .and_then(|k| k.get_raw_value("CuteCursor"))
        .is_ok()
}
fn delete(k: &RegKey, s: &str) -> Result<()> {
    match k.delete_value(s) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}
type Snapshot = Vec<Option<(u32, Vec<u8>)>>;
fn names() -> impl Iterator<Item = &'static str> {
    KEYS.into_iter().chain(["", "Scheme Source"])
}
fn snapshot(k: &RegKey) -> Result<Snapshot> {
    names()
        .map(|s| match k.get_raw_value(s) {
            Ok(v) => {
                ensure!(matches!(v.vtype, REG_SZ | REG_EXPAND_SZ | REG_DWORD));
                Ok(Some((v.vtype as u32, v.bytes)))
            }
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        })
        .collect()
}
fn values(k: &RegKey, v: &Snapshot) -> Result<()> {
    ensure!(v.len() == 19);
    for (s, x) in names().zip(v) {
        if let Some((t, b)) = x {
            let vtype = match t {
                1 => REG_SZ,
                2 => REG_EXPAND_SZ,
                4 => REG_DWORD,
                _ => anyhow::bail!("Registry type"),
            };
            k.set_raw_value(
                s,
                &RegValue {
                    vtype,
                    bytes: b.clone(),
                },
            )?
        } else {
            delete(k, s)?
        }
    }
    Ok(())
}
pub fn reload(flags: u32) -> Result<()> {
    unsafe {
        if SystemParametersInfoW(SPI_SETCURSORS, 0, std::ptr::null_mut(), flags) == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    Ok(())
}
fn write(k: &RegKey, v: &Snapshot) -> Result<()> {
    values(k, v)?;
    reload(SPIF_SENDCHANGE)
}
// Load the complete live scheme into Windows, then put the user's persistent registry values back.
pub fn temporary(paths: &[(usize, PathBuf)]) -> Result<()> {
    ensure!(paths.len() == KEYS.len());
    for (i, (r, p)) in paths.iter().enumerate() {
        ensure!(i == *r);
        validate(p)?;
    }
    let k = user().open_subkey_with_flags(r"Control Panel\Cursors", KEY_READ | KEY_SET_VALUE)?;
    let old = snapshot(&k)?;
    save(&root().join("before-live.json"), &serde_json::to_vec(&old)?)?;
    let mut v = old.clone();
    for (i, p) in paths {
        v[*i] = Some((1, p.to_str().context("Unicode")?.to_reg_value().bytes));
    }
    temporary_values(&k, &old, &v)
}
pub fn game_cursors() -> Result<()> {
    let k = user().open_subkey_with_flags(r"Control Panel\Cursors", KEY_READ | KEY_SET_VALUE)?;
    let old = snapshot(&k)?;
    temporary_values(&k, &old, &default_values()?)
}
fn temporary_values(k: &RegKey, old: &Snapshot, v: &Snapshot) -> Result<()> {
    let result = values(k, v).and_then(|_| reload(0));
    if let Err(e) = values(k, old) {
        values(k, old)?;
        reload(0)?;
        return Err(e);
    }
    result
}
pub fn backup(name: &str) -> Result<()> {
    save(
        &root().join(name),
        &serde_json::to_vec(&snapshot(&key()?)?)?,
    )
}
fn commit(next: Snapshot) -> Result<()> {
    let k = user().open_subkey_with_flags(r"Control Panel\Cursors", KEY_READ | KEY_SET_VALUE)?;
    let old = snapshot(&k)?;
    let bytes = serde_json::to_vec(&old)?;
    if !root().join("original.json").try_exists()? {
        save(&root().join("original.json"), &bytes)?
    }
    save(&root().join("undo.json"), &bytes)?;
    if let Err(e) = write(&k, &next) {
        write(&k, &old).with_context(|| format!("{e} / rollback"))?;
        return Err(e);
    }
    Ok(())
}
pub fn restore(name: &str) -> Result<()> {
    let snap: Snapshot = serde_json::from_slice(&crate::codec::read(&root().join(name))?)?;
    ensure!(snap.len() == 19);
    for (i, x) in snap.iter().enumerate() {
        if let Some((t, b)) = x {
            if i == 18 {
                ensure!(*t == 4 && b.len() == 4)
            } else {
                ensure!(matches!(t, 1 | 2) && b.len() % 2 == 0 && b.ends_with(&[0, 0]))
            }
        }
    }
    commit(snap)
}
pub fn defaults() -> Result<()> {
    commit(default_values()?)
}
fn default_values() -> Result<Snapshot> {
    let mut v = snapshot(&key()?)?;
    for (i, s) in [
        "arrow", "helpsel", "working", "busy", "cross", "beam", "pen", "unavail", "ns", "ew",
        "nwse", "nesw", "move", "up", "link", "pin", "person",
    ]
    .iter()
    .enumerate()
    {
        let mut p = PathBuf::from(std::env::var_os("SystemRoot").context("Windows")?)
            .join("Cursors")
            .join(format!("aero_{s}.cur"));
        if !p.exists() {
            p.set_extension("ani");
        }
        v[i] = Some((
            2,
            if p.exists() {
                p.to_string_lossy().to_string()
            } else {
                String::new()
            }
            .to_reg_value()
            .bytes,
        ))
    }
    v[17] = Some((1, "Windows Default".to_reg_value().bytes));
    v[18] = Some((4, 2u32.to_le_bytes().to_vec()));
    Ok(v)
}
pub fn validate(p: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let w: Vec<_> = p.as_os_str().encode_wide().chain([0]).collect();
    ensure!(w.len() < 260);
    unsafe {
        let h = LoadImageW(
            std::ptr::null_mut(),
            w.as_ptr(),
            IMAGE_CURSOR,
            0,
            0,
            LR_LOADFROMFILE,
        );
        if h.is_null() {
            return Err(std::io::Error::last_os_error()).with_context(|| p.display().to_string());
        }
        DestroyCursor(h);
    }
    Ok(())
}
pub fn apply(name: &str, paths: &[(usize, PathBuf)]) -> Result<()> {
    let mut v = snapshot(&key()?)?;
    for (i, p) in paths {
        validate(p)?;
        v[*i] = Some((1, p.to_str().context("Unicode")?.to_reg_value().bytes))
    }
    v[17] = Some((1, format!("CuteCursor · {name}").to_reg_value().bytes));
    v[18] = Some((4, 1u32.to_le_bytes().to_vec()));
    commit(v)
}
pub fn store_scheme(name: &str) -> Result<()> {
    let k = key()?;
    let mut list = vec![];
    for s in KEYS {
        let val = match k.get_value::<String, _>(s) {
            Ok(v) => v,
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        ensure!(!val.contains(','));
        list.push(val)
    }
    let (schemes, _) = user().create_subkey(r"Control Panel\Cursors\Schemes")?;
    let mut v = list.join(",").to_reg_value();
    v.vtype = REG_EXPAND_SZ;
    schemes.set_raw_value(format!("CuteCursor · {name}"), &v)?;
    Ok(())
}
#[cfg(test)]
#[test]
fn registry_read() {
    assert_eq!(snapshot(&key().unwrap()).unwrap().len(), 19)
}
#[test]
#[ignore = "Temporarily changes the current user's cursor scheme"]
fn live_scheme() -> Result<()> {
    let dir = root();
    fs::create_dir_all(&dir)?;
    let before = snapshot(&key()?)?;
    let theme = crate::library::Theme::builtin(7);
    let result = (|| -> Result<()> {
        theme.apply(None, 48)?;
        ensure!(status().contains("Strawberry"));
        let first = snapshot(&key()?)?;
        crate::library::Theme::builtin(12).apply(Some(0), 64)?;
        let after = snapshot(&key()?)?;
        ensure!(after[0] != first[0] && after[1..17] == first[1..17]);
        restore("undo.json")?;
        ensure!(snapshot(&key()?)? == first);
        let p = crate::motion::Pet::preset(34);
        apply("Cocoa Bunny", &crate::target::scheme(&p, true)?)?;
        let all = snapshot(&key()?)?;
        ensure!(all[..17].iter().all(Option::is_some));
        let running = crate::motion::start(p)?;
        ensure!(snapshot(&key()?)? == all);
        drop(running);
        reload(0)?;
        ensure!(snapshot(&key()?)? == all);
        let png = crate::codec::import(Path::new("assets/CuteCursor.png"))?;
        let single = crate::library::install(&png)?;
        apply(
            "Editor",
            &(0..17).map(|r| (r, single.clone())).collect::<Vec<_>>(),
        )?;
        let imported = snapshot(&key()?)?;
        ensure!(
            imported[..17]
                .iter()
                .all(|role| role.is_some() && role == &imported[0])
        );
        restore("undo.json")?;
        ensure!(snapshot(&key()?)? == all);
        defaults()?;
        ensure!(status() == "Windows Default");
        restore("undo.json")?;
        ensure!(snapshot(&key()?)? == all);
        restore("original.json")?;
        ensure!(snapshot(&key()?)? == before);
        Ok(())
    })();
    if snapshot(&key()?)? != before {
        write(
            &user().open_subkey_with_flags(r"Control Panel\Cursors", KEY_READ | KEY_SET_VALUE)?,
            &before,
        )?;
    }
    result?;
    ensure!(snapshot(&key()?)? == before);
    Ok(())
}
pub fn profile() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
        && parent.join("portable.flag").is_file()
    {
        return parent.join("Profile");
    }
    root()
}
pub fn moving() -> bool {
    unsafe {
        let mut gui: GUITHREADINFO = std::mem::zeroed();
        gui.cbSize = std::mem::size_of_val(&gui) as u32;
        GetGUIThreadInfo(0, &mut gui) != 0 && gui.flags & GUI_INMOVESIZE != 0
    }
}
