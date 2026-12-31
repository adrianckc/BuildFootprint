use crate::{capture, decode, integrity, local, now, render, tag, validate, Args, Snap, R};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub scope: String,
    pub disk: String,
    pub vhd: String,
    pub engine_id: String,
    pub engine_api: String,
    pub engine_store: String,
    pub builder_id: String,
}
impl Profile {
    fn validate(&self) -> R<()> {
        tag(&self.scope)?;
        if self.scope.contains(':') {
            return Err("receipt scope cannot contain ':'".into());
        }
        if self.disk.is_empty() {
            return Err("specify a local disk directory".into());
        }
        local::windows::host(&self.disk)?;
        for k in [&self.engine_id, &self.builder_id] {
            if !k.is_empty() {
                tag(k)?;
            }
        }
        if self.engine_api.is_empty() != self.engine_store.is_empty() {
            return Err("engine API and store must both be present or empty".into());
        }
        Ok(())
    }
}
#[derive(Debug, Default)]
pub struct Exports {
    pub engine: String,
    pub builder: String,
}
fn as_str(p: &Path) -> R<&str> {
    p.to_str().ok_or("non-UTF8 path is unsupported".into())
}
fn base(ws: &str) -> R<PathBuf> {
    let dir = local::path(ws, false)?;
    if !dir.is_dir() {
        return Err("select an existing private local workspace directory".into());
    }
    Ok(dir)
}
fn join(ws: &Path, name: &str) -> R<PathBuf> {
    let p = ws.join(name);
    local::path(as_str(&p)?, false)
}
fn file(p: &Path) -> R<String> {
    local::read(as_str(p)?)
}
fn write(p: &Path, s: &str) -> R<()> {
    local::save(as_str(p)?, s)
}
fn json<T: Serialize>(value: &T) -> R<String> {
    serde_json::to_string_pretty(value).map_err(|_| "serialization failed".into())
}
fn profile_file(ws: &Path, p: &str) -> R<PathBuf> {
    tag(p)?;
    if p.contains(':') {
        return Err("invalid profile ID".into());
    }
    Ok(ws.join(format!("profile-{p}.json")))
}
pub fn save_profile(ws: &str, p: &Profile) -> R<()> {
    p.validate()?;
    let w = base(ws)?;
    write(&profile_file(&w, &p.scope)?, &json(p)?)
}
pub fn load_profile(ws: &str, id: &str) -> R<Profile> {
    let w = base(ws)?;
    let p: Profile =
        serde_json::from_str(&file(&profile_file(&w, id)?)?).map_err(|_| "invalid profile")?;
    p.validate()?;
    if p.scope != id {
        return Err("profile ID mismatch".into());
    }
    Ok(p)
}
fn observe(p: &Profile, x: &Exports) -> R<Snap> {
    p.validate()?;
    let mut a = Args::from([
        ("--disk".into(), p.disk.clone()),
        ("--scope".into(), p.scope.clone()),
    ]);
    if !p.vhd.is_empty() {
        a.insert("--vhd".into(), p.vhd.clone());
    }
    if !x.engine.is_empty() {
        if p.engine_id.is_empty() {
            return Err("engine alias required for imported export".into());
        }
        a.insert("--engine-json".into(), x.engine.clone());
        a.insert("--engine-id".into(), p.engine_id.clone());
        if !p.engine_api.is_empty() {
            a.insert("--engine-api".into(), p.engine_api.clone());
            a.insert("--engine-store".into(), p.engine_store.clone());
        }
    }
    if !x.builder.is_empty() {
        if p.builder_id.is_empty() {
            return Err("builder alias required for imported export".into());
        }
        a.insert("--buildx-json".into(), x.builder.clone());
        a.insert("--builder-id".into(), p.builder_id.clone());
    }
    let s = capture(&a)?;
    validate(&s)?;
    Ok(s)
}
pub fn begin(ws: &str, p: &Profile, exports: &Exports) -> R<String> {
    let w = base(ws)?;
    let s = observe(p, exports)?;
    let id = format!("receipt-{}-{}", now()?, p.scope);
    let target = w.join(&id);
    let checked = local::path(as_str(&target)?, true)?;
    fs::create_dir(&checked).map_err(|_| "cannot create new receipt folder")?;
    write(&checked.join("profile.json"), &json(p)?)?;
    write(&checked.join("before.json"), &json(&s)?)?;
    integrity::seal_baseline(&checked)?;
    Ok(id)
}
fn receipt(ws: &str, id: &str) -> R<PathBuf> {
    if !id.starts_with("receipt-")
        || id.contains(':')
        || id.contains('/')
        || id.contains('\\')
        || id.len() > 120
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err("invalid receipt ID".into());
    }
    join(&base(ws)?, id)
}
pub fn resume_profile(ws: &str, id: &str) -> R<Profile> {
    let d = receipt(ws, id)?;
    let (profile, _) = integrity::baseline(&d)?;
    let p: Profile = serde_json::from_str(&profile).map_err(|_| "invalid receipt profile")?;
    p.validate()?;
    Ok(p)
}
pub fn finish(ws: &str, id: &str, p: &Profile, exports: &Exports) -> R<PathBuf> {
    let d = receipt(ws, id)?;
    let (profile, before) = integrity::baseline(&d)?;
    let recorded: Profile =
        serde_json::from_str(&profile).map_err(|_| "invalid baseline profile")?;
    if recorded != *p {
        return Err("profile changed: resume the receipt's original configuration".into());
    }
    for n in [
        "after.json",
        "receipt.html",
        "share.html",
        "share.json",
        integrity::COMPLETE,
    ] {
        if integrity::present(&d, n)? {
            return Err(
                "receipt already finished or incomplete; existing evidence is preserved".into(),
            );
        }
    }
    let a = decode(&before)?;
    let b = observe(p, exports)?;
    let full = render(&a, &b, "html", false)?;
    let share = render(&a, &b, "html", true)?;
    let share_json = render(&a, &b, "json", true)?;
    write(&d.join("after.json"), &json(&b)?)?;
    write(&d.join("receipt.html"), &full)?;
    write(&d.join("share.html"), &share)?;
    write(&d.join("share.json"), &share_json)?;
    integrity::seal_complete(&d)?;
    Ok(d)
}
pub fn history(ws: &str) -> R<Vec<String>> {
    let dir = base(ws)?;
    let mut out = Vec::new();
    let mut scanned = 0;
    for entry in fs::read_dir(dir).map_err(|_| "workspace unavailable")? {
        scanned += 1;
        if scanned > 5000 {
            return Err("workspace too large to list; use a dedicated directory".into());
        }
        let Ok(e) = entry else { continue };
        let Ok(name) = e.file_name().into_string() else {
            continue;
        };
        if !name.starts_with("receipt-") {
            continue;
        }
        let Ok(d) = receipt(ws, &name) else { continue };
        let state = if fs::symlink_metadata(d.join("share.json"))
            .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
            && fs::symlink_metadata(d.join("share.html"))
                .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
            && fs::symlink_metadata(d.join("receipt.html"))
                .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
            && fs::symlink_metadata(d.join("after.json"))
                .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
        {
            if integrity::present(&d, integrity::COMPLETE).unwrap_or(false) {
                "saved outputs / manifest present (unverified)"
            } else {
                "saved outputs / legacy or unsealed"
            }
        } else if fs::symlink_metadata(d.join("after.json")).is_ok() {
            "incomplete outputs"
        } else if fs::symlink_metadata(d.join("before.json"))
            .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
        {
            if integrity::present(&d, integrity::BASE).unwrap_or(false) {
                "baseline present / manifest present (unverified)"
            } else {
                "baseline present / legacy or unsealed"
            }
        } else {
            "incomplete"
        };
        out.push(format!("{name} | {state}"));
    }
    out.sort_unstable_by(|a, b| b.cmp(a));
    out.truncate(80);
    Ok(out)
}

pub fn verify_selected(ws: &str, id: &str) -> R<&'static str> {
    let d = receipt(ws, id)?;
    integrity::verify(as_str(&d)?)
}
