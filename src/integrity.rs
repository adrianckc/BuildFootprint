//! Fixed-member, bounded, read-only receipt verification. Hashes are local
//! accidental-change evidence, not authenticity, signatures or attestation.
use crate::{local, R};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
pub const BASE: &str = "BASELINE.sha256";
pub const COMPLETE: &str = "RECEIPT.sha256";
pub const BASE_FILES: [&str; 2] = ["profile.json", "before.json"];
pub const OUTPUTS: [&str; 4] = ["after.json", "receipt.html", "share.html", "share.json"];
const ALL: [&str; 7] = [
    "profile.json",
    "before.json",
    BASE,
    "after.json",
    "receipt.html",
    "share.html",
    "share.json",
];
fn text(p: &Path) -> R<&str> {
    p.to_str().ok_or("invalid local receipt path".into())
}
fn bytes(d: &Path, n: &str) -> R<Vec<u8>> {
    local::read_bytes(text(&d.join(n))?)
}
fn sha(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn line(n: &str, data: &[u8]) -> String {
    format!("{}  {n}\n", sha(data))
}
fn manifest(d: &Path, names: &[&str]) -> R<String> {
    let mut out = String::new();
    for n in names {
        out.push_str(&line(n, &bytes(d, n)?));
    }
    Ok(out)
}
pub fn present(d: &Path, n: &str) -> R<bool> {
    match fs::symlink_metadata(d.join(n)) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err("receipt member unavailable".into()),
    }
}
#[cfg(windows)]
pub fn seal_baseline(d: &Path) -> R<()> {
    let m = manifest(d, &BASE_FILES)?;
    local::save(text(&d.join(BASE))?, &m)
}
#[cfg(windows)]
pub fn seal_complete(d: &Path) -> R<()> {
    baseline(d)?;
    let m = manifest(d, &ALL)?;
    local::save(text(&d.join(COMPLETE))?, &m)
}
pub fn baseline(d: &Path) -> R<(String, String)> {
    if !present(d, BASE)? {
        return Err(
            "baseline has no integrity manifest; legacy Preview receipt cannot be verified".into(),
        );
    }
    let profile = bytes(d, BASE_FILES[0])?;
    let before = bytes(d, BASE_FILES[1])?;
    let expected = format!(
        "{}{}",
        line(BASE_FILES[0], &profile),
        line(BASE_FILES[1], &before)
    );
    if bytes(d, BASE)? != expected.as_bytes() {
        return Err("baseline contents differ from recorded SHA-256".into());
    }
    let p = String::from_utf8(profile).map_err(|_| "invalid profile encoding")?;
    let b = String::from_utf8(before).map_err(|_| "invalid before encoding")?;
    Ok((p, b))
}
pub fn verify(root: &str) -> R<&'static str> {
    let d = local::path(root, false)?;
    if !d.is_dir() {
        return Err("select one receipt folder".into());
    }
    baseline(&d)?;
    if present(&d, COMPLETE)? {
        if bytes(&d, COMPLETE)? != manifest(&d, &ALL)?.as_bytes() {
            return Err("completed receipt contents differ from recorded SHA-256".into());
        }
        Ok("Complete receipt: SHA-256 integrity verified (not authenticated).")
    } else {
        for n in OUTPUTS {
            if present(&d, n)? {
                return Err("receipt outputs incomplete or unsealed".into());
            }
        }
        Ok("Baseline: SHA-256 integrity verified (not authenticated).")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_vector() {
        assert_eq!(
            sha(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        )
    }
}
