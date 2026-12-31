#[cfg(windows)]
mod gui;
mod integrity;
mod local;
mod model;
mod report;
#[cfg(windows)]
mod session;
use model::*;
use std::collections::BTreeMap;
use std::process::ExitCode;
const HELP: &str = r#"BuildFootprint 1.0.0 Stable (offline) | Offline build-storage receipts
  buildfootprint snapshot --disk C:\ --scope NAME --out before.json
    [--vhd C:\example\disk.vhdx] [--engine-json engine.json --engine-id LOCAL_ALIAS]
    [--engine-api 1.57 --engine-store containerd]
    [--buildx-json buildx.jsonl --builder-id LOCAL_ALIAS]
  buildfootprint diff --before before.json --after after.json
    [--format text|html|json] [--out NEW_FILE] [--redact yes]
  buildfootprint demo [--format text|html|json] [--out NEW_FILE] [--redact yes]
  buildfootprint gui [--workspace EXISTING_LOCAL_FOLDER] [--lang en|zh-HK] [--theme light|dark] [--zoom 100|125|150|200]
  buildfootprint verify-receipt --receipt RECEIPT_FOLDER
  buildfootprint buildx-import --input FILE --builder-id ALIAS
  buildfootprint engine-import --input FILE --engine-id ALIAS [--engine-api 1.57 --engine-store containerd]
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
    let start = now()?;
    let scope = tag(get(m, "--scope")?)?;
    let mut engine = imported(m, "--engine-json", "--engine-id", engine)?;
    if let Some(ref mut e) = engine {
        apply_source(e, m)?
    } else if m.contains_key("--engine-api") || m.contains_key("--engine-store") {
        return Err("Engine declaration requires an export".into());
    }
    let engine_read_ms = if engine.is_some() { Some(now()?) } else { None };
    let builder = imported(m, "--buildx-json", "--builder-id", builder)?;
    let builder_read_ms = if builder.is_some() {
        Some(now()?)
    } else {
        None
    };
    let (disk_id, free_bytes) = local::windows::host(get(m, "--disk")?)?;
    let vhd = m
        .get("--vhd")
        .map(|s| local::windows::vhd(s, &disk_id))
        .transpose()?;
    let done = now()?;
    if done < start {
        return Err("host clock moved backwards during capture".into());
    }
    Ok(Snap {
        schema: 2,
        scope,
        captured_unix_ms: done,
        window_start_ms: Some(start),
        engine_read_ms,
        builder_read_ms,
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
#[cfg(windows)]
pub fn now() -> R<u64> {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "clock predates epoch")?
        .as_millis()
        .try_into()
        .map_err(|_| "clock out of range".into())
}
fn apply_source(e: &mut Engine, m: &Args) -> R<()> {
    match (m.get("--engine-api"), m.get("--engine-store")) {
        (None, None) => Ok(()),
        (Some(api), Some(store)) => {
            let s = EngineSource {
                api: api.clone(),
                store: store.clone(),
            };
            if !valid_source(&s, e.kind()) {
                return Err("incompatible Engine source declaration".into());
            }
            e.source = Some(s);
            Ok(())
        }
        _ => Err("supply both --engine-api and --engine-store".into()),
    }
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
        println!("BuildFootprint 1.0.0 Stable (offline)");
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
                    "--engine-api", "--engine-store",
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
                &["--before", "--after", "--format", "--out", "--redact"][..]
            } else {
                &["--format", "--out", "--redact"][..]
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
            let redacted=match m.get("--redact").map(String::as_str){None=>false,Some("yes")=>true,_=>return Err("--redact accepts yes".into())};
            let s=render(&a,&b,m.get("--format").map(String::as_str).unwrap_or("text"),redacted)?;
            if let Some(out) = m.get("--out") {
                local::save(out, &s)?;
                println!("Saved local report.");
            } else {
                println!("{s}")
            }
        }
        "engine-import"=>{
          let m=parse(tail,&["--input","--engine-id","--engine-api","--engine-store"])?;
          let mut e=engine(&local::read(get(&m,"--input")?)?,get(&m,"--engine-id")?)?;
          apply_source(&mut e,&m)?;
          println!("{}",serde_json::to_string_pretty(&e).map_err(|_|"could not encode import")?);
        }
        "buildx-import"=>{
            let m=parse(tail,&["--input","--builder-id"])?;
            let data=builder(&local::read(get(&m,"--input")?)?,get(&m,"--builder-id")?)?;
            println!("{}",serde_json::to_string_pretty(&data).map_err(|_|"could not encode import")?);
        }
        "verify-receipt"=>{
          let m=parse(tail,&["--receipt"])?;
          println!("{}", integrity::verify(get(&m,"--receipt")?)?);
        }
        "gui"=>{
          let _m=parse(tail,&["--workspace","--lang","--theme","--zoom"])?;
          #[cfg(windows)] gui::open(_m.get("--workspace").map(String::as_str), _m.get("--lang").map(String::as_str), _m.get("--theme").map(String::as_str), _m.get("--zoom").map(String::as_str))?;
          #[cfg(not(windows))] return Err("native Windows GUI unavailable on this platform".into());
        }
        "live-capture"=>return Err("live capture is blocked and unsupported in Stable (offline scope); use offline imports".into()),
        _ => return Err("unknown command; see --help".into()),
    };
    Ok(())
}
fn render(a: &Snap, b: &Snap, format: &str, redacted: bool) -> R<String> {
    let rows = compare(a, b)?;
    let raw=match format{
 "html"=>report::html_mode(a,b,&rows,redacted),
 "text"=>report::text(&rows),
 "json"=>serde_json::to_string_pretty(&serde_json::json!({"schema":2,"kind":"storage-diff","scope":if redacted{None}else{Some(&a.scope)},"origin":a.origin,"before_unix_ms":if redacted{None}else{Some(a.captured_unix_ms)},"after_unix_ms":if redacted{None}else{Some(b.captured_unix_ms)},"warning":report::WARNING,"redacted":redacted,"rows":rows,"capture":{"before_start_ms":if redacted{None}else{a.window_start_ms},"after_start_ms":if redacted{None}else{b.window_start_ms},"before_engine_import_read_ms":if redacted{None}else{a.engine_read_ms},"after_engine_import_read_ms":if redacted{None}else{b.engine_read_ms},"before_builder_import_read_ms":if redacted{None}else{a.builder_read_ms},"after_builder_import_read_ms":if redacted{None}else{b.builder_read_ms}},"attribution":"observed_not_causal"})).map_err(|_|"could not encode report")?,
 _=>return Err("format must be text, html, or json".into())};
    Ok(raw)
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
