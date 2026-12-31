mod local;
mod model;
mod report;
use model::*;
use std::collections::BTreeMap;
use std::process::ExitCode;
const HELP: &str = r#"BuildFootprint 0.1.0 Preview | Offline build-storage receipts
  buildfootprint snapshot --disk C:\ --scope NAME --out before.json
    [--vhd C:\example\disk.vhdx] [--engine-json engine.json --engine-id LOCAL_ALIAS]
    [--buildx-json buildx.jsonl --builder-id LOCAL_ALIAS]
  buildfootprint diff --before before.json --after after.json
    [--format text|html|json] [--out NEW_FILE]
  buildfootprint demo [--format text|html|json] [--out NEW_FILE]
Capture before a build, repeat after it, then diff. Snapshots are Windows-only;
offline diff and demo are portable. No Docker/WSL/VM connections or commands.
Local exports are optional. Off-host data must not be used. Unknown is not zero.
File inputs are limited to 8 MiB each. Existing outputs are never overwritten."#;
type Args = BTreeMap<String, String>;
fn parse(xs: &[String], allowed: &[&str]) -> R<Args> {
    let mut m = Args::new();
    if xs.len() % 2 != 0 {
        return Err("every option needs one value; see --help".into());
    }
    for c in xs.as_chunks::<2>().0 {
        if !allowed.contains(&c[0].as_str())
            || c[1].starts_with("--")
            || m.insert(c[0].clone(), c[1].clone()).is_some()
        {
            return Err("unknown option, missing value, or duplicate option; see --help".into());
        }
    }
    Ok(m)
}
fn get<'a>(a: &'a Args, k: &str) -> R<&'a str> {
    a.get(k).map(|s| s.as_str()).ok_or(format!("missing {k}"))
}
#[cfg(windows)]
fn imported<T>(m: &Args, p: &str, id: &str, f: impl Fn(&str, &str) -> R<T>) -> R<Option<T>> {
    match (m.get(p), m.get(id)) {
        (None, None) => Ok(None),
        (Some(file), Some(k)) => Ok(Some(f(&local::read(file)?, k)?)),
        _ => Err(format!("supply both {p} and {id}")),
    }
}
#[cfg(windows)]
fn capture(m: &Args) -> R<Snap> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let scope = tag(get(m, "--scope")?)?;
    let engine = imported(m, "--engine-json", "--engine-id", engine)?;
    let builder = imported(m, "--buildx-json", "--builder-id", builder)?;
    let (disk_id, free_bytes) = local::windows::host(get(m, "--disk")?)?;
    let vhd = m
        .get("--vhd")
        .map(|s| local::windows::vhd(s, &disk_id))
        .transpose()?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "clock predates epoch")?
        .as_millis();
    Ok(Snap {
        schema: 1,
        scope,
        captured_unix_ms: now.try_into().map_err(|_| "clock out of range")?,
        origin: "windows".into(),
        disk_id,
        free_bytes,
        vhd,
        engine,
        builder,
    })
}
#[cfg(not(windows))]
fn capture(_: &Args) -> R<Snap> {
    Err("native capture requires Windows; use demo or diff on this platform".into())
}
fn decode(s: &str) -> R<Snap> {
    let a: Snap = serde_json::from_str(s).map_err(|_| "invalid snapshot document")?;
    validate(&a)?;
    Ok(a)
}
fn run(x: &[String]) -> R<()> {
    if x.is_empty() || x == ["--help"] || x == ["help"] {
        println!("{HELP}");
        return Ok(());
    }
    if x == ["--version"] {
        println!("BuildFootprint 0.1.0 Preview");
        return Ok(());
    }
    let (cmd, tail) = x.split_first().unwrap();
    match cmd.as_str() {
        "snapshot" => {
            let m = parse(
                tail,
                &[
                    "--disk",
                    "--out",
                    "--scope",
                    "--vhd",
                    "--engine-json",
                    "--engine-id",
                    "--buildx-json",
                    "--builder-id",
                ],
            )?;
            let out = get(&m, "--out")?;
            let s = capture(&m)?;
            validate(&s)?;
            local::save(
                out,
                &serde_json::to_string_pretty(&s).map_err(|_| "could not encode snapshot")?,
            )?;
            println!("Saved one local snapshot. Missing layers are unknown, not zero.");
        }
        "diff" | "demo" => {
            let allowed = if cmd == "diff" {
                &["--before", "--after", "--format", "--out"][..]
            } else {
                &["--format", "--out"][..]
            };
            let m = parse(tail, allowed)?;
            let (a, b) = if cmd == "demo" {
                (
                    decode(include_str!("../examples/before.json"))?,
                    decode(include_str!("../examples/after.json"))?,
                )
            } else {
                (
                    decode(&local::read(get(&m, "--before")?)?)?,
                    decode(&local::read(get(&m, "--after")?)?)?,
                )
            };
            let rows = compare(&a, &b)?;
            let s=match m.get("--format").map(|s|s.as_str()).unwrap_or("text"){
 "html"=>report::html(&a,&b,&rows),"text"=>report::text(&rows),"json"=>serde_json::to_string_pretty(&serde_json::json!({"schema":1,"kind":"storage-diff","scope":a.scope,"origin":a.origin,"before_unix_ms":a.captured_unix_ms,"after_unix_ms":b.captured_unix_ms,"warning":report::WARNING,"rows":rows,"engine_scope_match":a.engine.as_ref().zip(b.engine.as_ref()).map(|(a,b)|a.scope==b.scope),"builder_scope_match":a.builder.as_ref().zip(b.builder.as_ref()).map(|(a,b)|a.scope==b.scope)})).map_err(|_|"could not encode report")?,_=>return Err("format must be text, html, or json".into())};
            if let Some(out) = m.get("--out") {
                local::save(out, &s)?;
                println!("Saved local report.");
            } else {
                println!("{s}")
            }
        }
        _ => return Err("unknown command; see --help".into()),
    };
    Ok(())
}
fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("BuildFootprint: {e}");
            ExitCode::from(2)
        }
    }
}
#[cfg(test)]
mod tests;
