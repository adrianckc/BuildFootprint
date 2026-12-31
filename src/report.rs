use crate::model::{Row, Snap};
pub const WARNING:&str="Changes are observations, not build attribution. Host activity and other builds can run concurrently. These layers overlap; never add the rows. Unknown is not zero.";
fn human(n: i128, unit: &str, sign: bool) -> String {
    let prefix = if sign && n > 0 { "+" } else { "" };
    let u = n.unsigned_abs();
    if unit == "bytes" && u >= 1024 {
        let (k, f) = if u >= 1073741824 {
            ("GiB", 1073741824.0)
        } else if u >= 1048576 {
            ("MiB", 1048576.0)
        } else {
            ("KiB", 1024.0)
        };
        format!("{prefix}{:.2} {k}", n as f64 / f)
    } else if unit == "bytes" {
        format!("{prefix}{n} B")
    } else {
        format!("{prefix}{n}")
    }
}
pub fn text(rows: &[Row]) -> String {
    let mut s = format!("BuildFootprint | After minus before\n{WARNING}\n\n");
    for r in rows {
        s.push_str(&format!(
            "{:34} {:>14}\n",
            r.measure,
            r.change
                .map(|n| human(n, r.unit, true))
                .unwrap_or("unknown".into())
        ))
    }
    s
}
#[cfg(test)]
pub fn html(a: &Snap, b: &Snap, rows: &[Row]) -> String {
    html_mode(a, b, rows, false)
}
pub fn html_mode(a: &Snap, b: &Snap, rows: &[Row], redacted: bool) -> String {
    let mut h = String::from(
        r#"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'"><title>BuildFootprint — storage receipt</title><style>
 :root{color-scheme:light dark;--bg:#f5f4ee;--paper:#fffefa;--ink:#1a2929;--muted:#4d6360;--accent:#086851;--line:#c3d3cc}*{box-sizing:border-box}body{background:var(--bg);color:var(--ink);font:16px/1.55 system-ui,sans-serif;margin:0;padding:clamp(16px,5vw,64px)}main{max-width:990px;margin:auto;background:var(--paper);border:1px solid var(--line);padding:clamp(18px,4vw,52px)}h1{font-size:clamp(30px,5vw,52px);line-height:1.04;letter-spacing:-.045em;margin:12px 0}h2{font-size:21px;letter-spacing:-.02em;margin:32px 0 4px}p{max-width:740px;margin:9px 0}.k{font:bold 12px/1.6 ui-monospace,monospace;text-transform:uppercase;letter-spacing:.13em;color:var(--accent)}.meta,small{color:var(--muted)}.wrap{overflow:auto}table{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums;margin:14px 0}td,th{padding:10px 8px;border-bottom:1px solid var(--line);text-align:right;white-space:nowrap}th{font-size:12px;color:var(--muted)}td:first-child,th:first-child{text-align:left;white-space:normal}td:last-child{font-weight:700}.w{border-left:4px solid var(--accent);padding:8px 14px;margin:22px 0}details{font-size:14px}code{word-break:break-word}@media(prefers-color-scheme:dark){:root{--bg:#131c1c;--paper:#192424;--ink:#eff5ec;--muted:#adc2bc;--accent:#81dab3;--line:#394e47}}@media print{body,main{padding:8px;border:0}details{display:block}}</style><main><div class=k>BuildFootprint / Local evidence receipt</div><h1>Where did the space go?</h1>"#,
    );
    let source = if a.origin == "synthetic" {
        "SYNTHETIC EXAMPLE"
    } else {
        "Windows host"
    };
    if redacted {
        h.push_str(&format!("<p class=meta>Redacted receipt · {source}. Local aliases, paths, IDs, exact timestamps omitted. Usage values remain.</p>"))
    } else {
        h.push_str(&format!("<p class=meta>Scope: <code>{}</code> · {source} · interval {:.1} seconds</p><p><small>Before / after (Unix milliseconds): {} / {}. Imported exports are not timestamp-attested by BuildFootprint.</small></p>",a.scope,(b.captured_unix_ms-a.captured_unix_ms)as f64/1000.,a.captured_unix_ms,b.captured_unix_ms));
    }
    h.push_str(&format!("<p class=w>{WARNING}</p>"));
    for (title, sub, group) in [
        (
            "01 / Host disk",
            "Space available to this user on the selected volume.",
            &rows[..1],
        ),
        (
            "02 / Selected virtual disk file",
            "Optional metadata only. A replaced or inaccessible file has no attributable change.",
            &rows[1..3],
        ),
        (
            "03 / Docker Engine export",
            "Operator-supplied local evidence; no daemon was contacted.",
            &rows[3..7],
        ),
        (
            "04 / Buildx builder export",
            "Record sizes for one named builder, not a forecast of reclaimed space.",
            &rows[7..10],
        ),
        ("05 / Modern typed Engine usage","Image, container, volume and Engine BuildCache reports are independent of selected Buildx builder usage.",&rows[10..]),
    ] {
        h.push_str(&format!("<h2>{title}</h2><p class=meta>{sub}</p><div class=wrap><table><thead><tr><th scope=col>Measure</th><th scope=col>Before</th><th scope=col>After</th><th scope=col>Change</th></tr></thead><tbody>"));
        for r in group {
            let fmt = |x: Option<u64>| {
                x.map(|n| human(n as i128, r.unit, false))
                    .unwrap_or("unknown".into())
            };
            let d = r
                .change
                .map(|n| human(n, r.unit, true))
                .unwrap_or(if r.status=="conflicting_scope_or_source"{"not comparable".into()}else{"unknown".into()});
            h.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{d}</td></tr>",
                r.measure,
                fmt(r.before),
                fmt(r.after)
            ))
        }
        h.push_str("</tbody></table></div>")
    }
    h.push_str("<details><summary>Reading unknown values and sharing this receipt</summary><p>Unknown means not provided, unavailable, or not comparable. Buildx and Engine scopes are independent. Snapshot files contain local identifiers and storage usage; review them before sharing. This report omits volume and file IDs; redacted mode also omits aliases and absolute timestamps. No data is uploaded.</p></details></main></html>");
    h
}
