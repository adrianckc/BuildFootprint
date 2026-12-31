use serde::{Deserialize, Serialize};
use serde_json::Value;
// JSON object keys are evidence fields, not an override mechanism.
struct Strict(Value);
impl<'de> serde::Deserialize<'de> for Strict {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Strict;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "JSON")
            }
            fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Strict, E> {
                Ok(Strict(Value::Bool(v)))
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_string<E: serde::de::Error>(self, v: String) -> Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Strict, E> {
                Ok(Strict(Value::Null))
            }
            fn visit_none<E: serde::de::Error>(self) -> Result<Strict, E> {
                Ok(Strict(Value::Null))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<Strict, A::Error> {
                let mut out = Vec::new();
                while let Some(Strict(v)) = a.next_element()? {
                    out.push(v)
                }
                Ok(Strict(Value::Array(out)))
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut a: A) -> Result<Strict, A::Error> {
                let mut out = serde_json::Map::new();
                while let Some((k, Strict(v))) = a.next_entry::<String, Strict>()? {
                    if out.insert(k, v).is_some() {
                        return Err(serde::de::Error::custom("duplicate JSON key"));
                    }
                }
                Ok(Strict(Value::Object(out)))
            }
        }
        d.deserialize_any(V)
    }
}
use std::collections::HashSet;
pub type R<T> = Result<T, String>;
pub const LIMIT: u64 = 8 * 1024 * 1024;
pub fn tag(s: &str) -> R<String> {
    if s.is_empty()
        || s.len() > 72
        || !s
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || b"._-:".contains(&x))
    {
        return Err("use a 1-72 character scope or ID containing letters, digits, dot, dash, underscore or colon".into());
    }
    Ok(s.to_owned())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snap {
    pub schema: u8,
    pub scope: String,
    pub captured_unix_ms: u64,
    pub origin: String,
    pub disk_id: String,
    pub free_bytes: u64,
    pub vhd: Option<Vhd>,
    pub engine: Option<Engine>,
    pub builder: Option<Builder>,
    #[serde(default)]
    pub window_start_ms: Option<u64>,
    #[serde(default)]
    pub engine_read_ms: Option<u64>,
    #[serde(default)]
    pub builder_read_ms: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vhd {
    pub identity: Option<String>,
    pub length: Option<u64>,
    pub allocated: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Engine {
    pub scope: String,
    pub layers_size: Option<u64>,
    #[serde(default)]
    pub cli_approx_bytes: Option<u64>,
    pub images: Option<u64>,
    pub with_shared: Option<u64>,
    #[serde(default)]
    pub modern: Option<ModernUsage>,
    #[serde(default)]
    pub source: Option<EngineSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub bytes: Option<u64>,
    pub total: Option<u64>,
    pub active: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModernUsage {
    pub image: Option<Usage>,
    pub container: Option<Usage>,
    pub volume: Option<Usage>,
    pub cache: Option<Usage>,
    pub transitional: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EngineSource {
    pub api: String,
    pub store: String,
}
impl Engine {
    pub fn kind(&self) -> &str {
        if self.modern.is_some() {
            "typed-api"
        } else if self.cli_approx_bytes.is_some() {
            "rounded-cli"
        } else {
            "classic-api"
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Builder {
    pub scope: String,
    pub private_bytes: u64,
    pub shared_bytes: u64,
    pub records: u64,
    #[serde(default)]
    pub rounded: bool,
}
fn number(v: &Value) -> R<u64> {
    let n: u64 = match v {
        Value::String(s) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => {
            s.parse().map_err(|_| String::from("size overflow"))
        }
        v => v
            .as_u64()
            .ok_or(String::from("missing or invalid unsigned byte count")),
    }?;
    if n > i64::MAX as u64 {
        return Err("metric exceeds signed range".into());
    }
    Ok(n)
}
fn human_size_bytes(display: &str) -> R<u64> {
    let cut = display
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .ok_or("missing Docker size unit")?;
    let token = &display[..cut];
    let unit = display[cut..].trim();
    let factor: u128 = match unit {
        "B" => 1,
        "kB" | "KB" => 1_000,
        "MB" => 1_000_000,
        "GB" => 1_000_000_000,
        "TB" => 1_000_000_000_000,
        "PB" => 1_000_000_000_000_000,
        _ => return Err("unsupported Docker size unit".into()),
    };
    let (whole, frac) = token.split_once('.').unwrap_or((token, ""));
    if whole.is_empty()
        || frac.len() > 12
        || (token.contains('.') && frac.is_empty())
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err("invalid Docker size".into());
    }
    let n: u64 = whole.parse().map_err(|_| "invalid Docker size")?;
    let decimals: u64 = if frac.is_empty() {
        0
    } else {
        frac.parse().map_err(|_| "invalid Docker size")?
    };
    let rounded: u64 = (u128::from(n) * factor
        + u128::from(decimals) * factor / 10u128.pow(frac.len() as u32))
    .try_into()
    .map_err(|_| "Docker size overflow")?;
    if rounded > i64::MAX as u64 {
        return Err("metric exceeds signed range".into());
    }
    Ok(rounded)
}
pub fn engine(s: &str, scope: &str) -> R<Engine> {
    let mut entries = serde_json::Deserializer::from_str(s)
        .into_iter::<Strict>()
        .map(|v| v.map(|x| x.0));
    let j = entries
        .next()
        .ok_or("empty Docker report")?
        .map_err(|_| "invalid Docker JSON")?;
    if j.get("Type").is_some() {
        let mut out = None;
        for v in std::iter::once(Ok(j)).chain(entries) {
            let row = v.map_err(|_| "invalid Docker summary JSON row")?;
            let kind = row
                .get("Type")
                .and_then(Value::as_str)
                .ok_or("missing Docker summary Type")?;
            if kind != "Images" {
                continue;
            }
            if out.is_some() {
                return Err("duplicate Images row".into());
            }
            let display = row
                .get("Size")
                .and_then(Value::as_str)
                .ok_or("missing Images Size")?
                .trim();
            let rounded = human_size_bytes(display)?;
            let images = row.get("TotalCount").map(number).transpose()?;
            out = Some(Engine {
                scope: tag(scope)?,
                layers_size: None,
                cli_approx_bytes: Some(rounded),
                images,
                with_shared: None,
                modern: None,
                source: None,
            });
        }
        return out.ok_or("Images row missing from Docker summary".into());
    }
    if entries.next().is_some() {
        return Err("expected exactly one Engine API object".into());
    }
    let obj = j.as_object().ok_or("expected Engine object")?;
    // API >=1.52 introduced typed summaries. Prefer typed fields when both
    // forms exist; old layer and new image bytes differ in meaning.
    let keys = [
        "ImageUsage",
        "ContainerUsage",
        "VolumeUsage",
        "BuildCacheUsage",
    ];
    if keys.iter().any(|k| obj.contains_key(*k)) {
        fn optional(m: &serde_json::Map<String, Value>, k: &str) -> R<Option<u64>> {
            match m.get(k) {
                None | Some(Value::Null) => Ok(None),
                Some(v) if v.as_i64() == Some(-1) => Ok(None),
                Some(v) => Ok(Some(number(v)?)),
            }
        }
        fn usage(v: Option<&Value>) -> R<Option<Usage>> {
            match v {
                None | Some(Value::Null) => Ok(None),
                Some(v) => {
                    let o = v.as_object().ok_or("invalid typed Engine usage object")?;
                    let out = Usage {
                        bytes: optional(o, "TotalSize")?,
                        total: optional(o, "TotalCount")?,
                        active: optional(o, "ActiveCount")?,
                    };
                    if out.active.zip(out.total).is_some_and(|(x, y)| x > y) {
                        return Err("active count exceeds total count".into());
                    }
                    Ok(Some(out))
                }
            }
        }
        let modern = ModernUsage {
            image: usage(obj.get("ImageUsage"))?,
            container: usage(obj.get("ContainerUsage"))?,
            volume: usage(obj.get("VolumeUsage"))?,
            cache: usage(obj.get("BuildCacheUsage"))?,
            transitional: obj.contains_key("LayersSize") || obj.contains_key("Images"),
        };
        return Ok(Engine {
            scope: tag(scope)?,
            layers_size: None,
            cli_approx_bytes: None,
            images: None,
            with_shared: None,
            modern: Some(modern),
            source: None,
        });
    }
    if !obj.contains_key("LayersSize") && !obj.contains_key("Images") {
        return Err("not a supported Engine usage document".into());
    }
    let layers_size = match obj.get("LayersSize") {
        None | Some(Value::Null) => None,
        Some(v) if v.as_i64() == Some(-1) => None,
        Some(v) => Some(number(v)?),
    };
    let (images, with_shared) = match obj.get("Images") {
        None | Some(Value::Null) => (None, None),
        Some(v) => {
            let a = v.as_array().ok_or("invalid Images array")?;
            let mut count = Some(0u64);
            for i in a {
                let k = i
                    .as_object()
                    .ok_or("non-object image row")?
                    .get("SharedSize");
                match k {
                    None | Some(Value::Null) => count = None,
                    Some(v) if v.as_i64() == Some(-1) => count = None,
                    Some(v) => {
                        let n = number(v)?;
                        if n > 0 {
                            count = count.map(|c| c + 1)
                        }
                    }
                }
            }
            (Some(a.len() as u64), count)
        }
    };
    Ok(Engine {
        scope: tag(scope)?,
        layers_size,
        cli_approx_bytes: None,
        images,
        with_shared,
        modern: None,
        source: None,
    })
}
pub fn builder(s: &str, scope: &str) -> R<Builder> {
    if s.trim().is_empty() {
        return Err(
            "empty Buildx export is ambiguous (failed capture or no records); omit it".into(),
        );
    }
    let mut a = Builder {
        scope: tag(scope)?,
        private_bytes: 0,
        shared_bytes: 0,
        records: 0,
        rounded: false,
    };
    let mut ids = HashSet::new();
    for item in serde_json::Deserializer::from_str(s)
        .into_iter::<Strict>()
        .map(|v| v.map(|x| x.0))
    {
        let row = item.map_err(|_| "invalid Buildx JSON records")?;
        let id = row
            .get("ID")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty() && s.len() <= 256)
            .ok_or("invalid Buildx ID")?;
        if !ids.insert(id.to_owned()) {
            return Err("duplicate Buildx ID; refusing ambiguous sum".into());
        }
        let raw = row.get("Size").ok_or("missing Buildx Size")?;
        let size = match raw {
            Value::String(t) if !t.bytes().all(|b| b.is_ascii_digit()) => {
                a.rounded = true;
                human_size_bytes(t.trim())?
            }
            _ => number(raw)?,
        };
        let shared = row
            .get("Shared")
            .and_then(Value::as_bool)
            .ok_or("missing Buildx Shared flag")?;
        let sum = if shared {
            &mut a.shared_bytes
        } else {
            &mut a.private_bytes
        };
        *sum = sum
            .checked_add(size)
            .filter(|n| *n <= i64::MAX as u64)
            .ok_or("Buildx byte sum overflow")?;
        a.records += 1;
    }
    Ok(a)
}
pub fn validate(s: &Snap) -> R<()> {
    if ![1, 2].contains(&s.schema)
        || s.captured_unix_ms == 0
        || !["synthetic", "windows"].contains(&s.origin.as_str())
    {
        return Err("unsupported snapshot schema, origin or timestamp".into());
    }
    tag(&s.scope)?;
    tag(&s.disk_id)?;
    if s.window_start_ms
        .is_some_and(|t| t > s.captured_unix_ms || t == 0)
    {
        return Err("invalid snapshot observation interval".into());
    }
    for (time, has) in [
        (s.engine_read_ms, s.engine.is_some()),
        (s.builder_read_ms, s.builder.is_some()),
    ] {
        if time.is_some_and(|t| {
            !has || t == 0
                || t > s.captured_unix_ms
                || s.window_start_ms.is_none_or(|start| t < start)
        }) {
            return Err("invalid import observation time".into());
        }
    }
    if s.schema == 1
        && (s.window_start_ms.is_some()
            || s.engine_read_ms.is_some()
            || s.builder_read_ms.is_some()
            || s.builder.as_ref().is_some_and(|x| x.rounded)
            || s.engine
                .as_ref()
                .is_some_and(|x| x.modern.is_some() || x.source.is_some()))
    {
        return Err("schema 1 cannot carry schema 2 fields".into());
    }
    let mut metrics = vec![Some(s.free_bytes)];
    if let Some(x) = &s.vhd {
        metrics.extend([x.length, x.allocated]);
    }
    if let Some(x) = &s.engine {
        metrics.extend([x.images, x.with_shared, x.layers_size, x.cli_approx_bytes]);
        if let Some(m) = &x.modern {
            if x.layers_size.is_some()
                || x.cli_approx_bytes.is_some()
                || x.images.is_some()
                || x.with_shared.is_some()
            {
                return Err("conflicting classic and typed metrics".into());
            }
            for u in [&m.image, &m.container, &m.volume, &m.cache]
                .into_iter()
                .flatten()
            {
                if u.active.zip(u.total).is_some_and(|(a, t)| a > t) {
                    return Err("typed active count exceeds total".into());
                }
                metrics.extend([u.bytes, u.total, u.active])
            }
        } else if x.layers_size.is_some() && x.cli_approx_bytes.is_some() {
            return Err("conflicting rounded and exact metrics".into());
        }
        if let Some(source) = &x.source {
            if !valid_source(source, x.kind()) {
                return Err("invalid or incompatible Engine API/store declaration".into());
            }
        }
    }
    if let Some(x) = &s.builder {
        metrics.extend([Some(x.private_bytes), Some(x.shared_bytes), Some(x.records)]);
    }
    if metrics.into_iter().flatten().any(|n| n > i64::MAX as u64) {
        return Err("metric exceeds supported signed 64-bit range".into());
    }
    if let Some(v) = &s.vhd {
        if let Some(ref id) = v.identity {
            tag(id)?;
        } else if v.length.is_some() || v.allocated.is_some() {
            return Err("VHD metrics without identity".into());
        }
    }
    if let Some(e) = &s.engine {
        tag(&e.scope)?;
        if let Some(shared) = e.with_shared {
            if e.images.is_none_or(|n| shared > n) {
                return Err("invalid engine shared image count".into());
            }
        }
    }
    if let Some(b) = &s.builder {
        tag(&b.scope)?;
    }
    Ok(())
}
pub fn valid_source(s: &EngineSource, kind: &str) -> bool {
    let api = s.api.strip_prefix("1.").and_then(|v| v.parse::<u16>().ok());
    let version_ok = match kind {
        "typed-api" => api.is_some_and(|v| (52..=57).contains(&v)),
        "classic-api" => api.is_some_and(|v| (47..=52).contains(&v)),
        "rounded-cli" => s.api == "cli",
        _ => false,
    };
    version_ok && ["classic", "containerd", "windowsfilter", "unknown"].contains(&s.store.as_str())
}
#[derive(Serialize)]
pub struct Row {
    pub key: &'static str,
    pub measure: &'static str,
    pub unit: &'static str,
    pub before: Option<u64>,
    pub after: Option<u64>,
    pub change: Option<i128>,
    pub note: &'static str,
    pub status: &'static str,
}
fn row(
    key: &'static str,
    measure: &'static str,
    unit: &'static str,
    x: Option<u64>,
    y: Option<u64>,
    same: bool,
    note: &'static str,
) -> Row {
    Row {
        key,
        measure,
        unit,
        before: x,
        after: y,
        change: if same {
            x.zip(y).map(|(v, w)| w as i128 - v as i128)
        } else {
            None
        },
        note,
        status: if !same && x.is_some() && y.is_some() {
            "conflicting_scope_or_source"
        } else if x.is_none() || y.is_none() {
            "missing"
        } else {
            "observed"
        },
    }
}
pub fn compare(a: &Snap, b: &Snap) -> R<Vec<Row>> {
    validate(a)?;
    validate(b)?;
    if a.scope != b.scope || a.disk_id != b.disk_id || a.origin != b.origin {
        return Err(
            "different experiment, host volume, or evidence origin; compare like with like".into(),
        );
    }
    if a.captured_unix_ms >= b.captured_unix_ms
        || b.window_start_ms.is_some_and(|t| t < a.captured_unix_ms)
    {
        return Err("after timestamp must be later than before".into());
    }
    let (v, w) = (a.vhd.as_ref(), b.vhd.as_ref());
    let vmatch = v
        .and_then(|v| v.identity.as_ref())
        .zip(w.and_then(|w| w.identity.as_ref()))
        .is_some_and(|(a, b)| a == b);
    let (e, f) = (a.engine.as_ref(), b.engine.as_ref());
    let ematch = e
        .zip(f)
        .is_some_and(|(a, b)| a.scope == b.scope && a.kind() == b.kind() && a.source == b.source);
    let (c, d) = (a.builder.as_ref(), b.builder.as_ref());
    let cmatch = c.zip(d).is_some_and(|(a, b)| a.scope == b.scope);
    let byte_match = cmatch && c.zip(d).is_some_and(|(a, b)| a.rounded == b.rounded);
    let rounded = c.is_some_and(|a| a.rounded) || d.is_some_and(|b| b.rounded);
    let mut rows = vec![
        row(
            "host_free",
            "Host space available to caller",
            "bytes",
            Some(a.free_bytes),
            Some(b.free_bytes),
            true,
            "A negative change means less free space. All concurrent work is included.",
        ),
        row(
            "vhd_length",
            "VHD file length",
            "bytes",
            v.and_then(|x| x.length),
            w.and_then(|x| x.length),
            vmatch,
            "File length, not guest capacity or guest-used space.",
        ),
        row(
            "vhd_alloc",
            "VHD filesystem allocation",
            "bytes",
            v.and_then(|x| x.allocated),
            w.and_then(|x| x.allocated),
            vmatch,
            "Local OS-reported allocation, not underlying device blocks.",
        ),
        row(
            "engine_layers",
            "Engine image-layer storage",
            "bytes",
            e.and_then(|x| x.layers_size),
            f.and_then(|x| x.layers_size),
            ematch,
            "Imported Engine LayersSize; shared layers are not added again.",
        ),
        row(
            "engine_images",
            "Engine image records",
            "count",
            e.and_then(|x| x.images),
            f.and_then(|x| x.images),
            ematch,
            "Number of returned image records, not running containers.",
        ),
        row(
            "engine_shared",
            "Images reporting shared bytes",
            "count",
            e.and_then(|x| x.with_shared),
            f.and_then(|x| x.with_shared),
            ematch,
            "Count, not bytes. Per-image shared sizes overlap.",
        ),
        row(
            "engine_summary_approx",
            "CLI image storage (approx.)",
            "bytes",
            e.and_then(|x| x.cli_approx_bytes),
            f.and_then(|x| x.cli_approx_bytes),
            ematch,
            "Derived from rounded Docker CLI sizes, not exact layer-byte measurement.",
        ),
        row(
            "buildx_private",
            if rounded {
                "Buildx private record sizes (approx.)"
            } else {
                "Buildx private record sizes"
            },
            "bytes",
            c.map(|x| x.private_bytes),
            d.map(|x| x.private_bytes),
            byte_match,
            "Sum of non-shared records; human-unit input rounded, not host free space.",
        ),
        row(
            "buildx_shared",
            if rounded {
                "Buildx shared record sizes (approx.)"
            } else {
                "Buildx shared record sizes"
            },
            "bytes",
            c.map(|x| x.shared_bytes),
            d.map(|x| x.shared_bytes),
            byte_match,
            "Reported shared records; human-unit input rounded. Not a reclaimable-space promise.",
        ),
        row(
            "buildx_records",
            "Buildx cache records",
            "count",
            c.map(|x| x.records),
            d.map(|x| x.records),
            cmatch,
            "Includes mutable records. Not a count of builds.",
        ),
    ];
    let extract = |m: Option<&Engine>, ix: usize, field: usize| -> Option<u64> {
        let m = m?.modern.as_ref()?;
        let u = [&m.image, &m.container, &m.volume, &m.cache][ix].as_ref()?;
        [u.bytes, u.total, u.active][field]
    };
    // Constant row names avoid retaining names, paths or Docker descriptions.
    let keys = [
        [
            "engine_image_total_bytes",
            "engine_image_total_count",
            "engine_image_active_count",
        ],
        [
            "engine_container_total_bytes",
            "engine_container_total_count",
            "engine_container_active_count",
        ],
        [
            "engine_volume_total_bytes",
            "engine_volume_total_count",
            "engine_volume_active_count",
        ],
        [
            "engine_cache_total_bytes",
            "engine_cache_total_count",
            "engine_cache_active_count",
        ],
    ];
    let names = [
        [
            "Engine image reported usage",
            "Engine image total count",
            "Engine image active count",
        ],
        [
            "Engine container reported usage",
            "Engine container total count",
            "Engine container active count",
        ],
        [
            "Engine volume reported usage",
            "Engine volume total count",
            "Engine volume active count",
        ],
        [
            "Engine build-cache reported usage",
            "Engine build-cache total count",
            "Engine build-cache active count",
        ],
    ];
    for ix in 0..names.len() {
        for field in 0..3 {
            rows.push(row(
                keys[ix][field],
                names[ix][field],
                if field == 0 { "bytes" } else { "count" },
                extract(e, ix, field),
                extract(f, ix, field),
                ematch,
                "Reported typed Engine usage; no physical-host or reclaimable-byte inference.",
            ));
        }
    }
    Ok(rows)
}
