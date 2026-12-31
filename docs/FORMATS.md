# Evidence contracts (schema 1)

## Inputs you already have

The Windows host is measured directly. Optional Docker evidence is a file import; there is **no** connection, discovery, Docker context switching or process launch. Keep the same intended machine, alias, local engine, builder and filtering on both sides. Use fresh, unfiltered exports taken next to each capture. Raw export files may contain private repository tags, descriptions, image IDs and volume names: do not publish them. Unselected fields are ignored, not preserved in the snapshot.

| Input | Accepted | Output |
|---|---|---|
| Engine classic API object | `LayersSize` in bytes; optional `Images` array with `SharedSize` per image | Layer bytes; image count; count of images reporting shared bytes. Missing, null or sentinel -1 is unknown. Never adds overlapping shared bytes. |
| Engine CLI JSON objects | UTF-8 JSON rows from `docker system df --format '{{json .}}'` with Images `Type`, SI `Size` and optional `TotalCount` | Rounded approximate image bytes, separate from exact API bytes. Unknown shared count. Sizes with unrecognized units are rejected. |
| Buildx JSON stream | Complete exported JSON objects with unique `ID`, unsigned integer or digit-string `Size` in bytes, Boolean `Shared` | Per-builder sums of shared versus private record sizes plus count. Duplicate IDs, rounded sizes, missing Shared flags and blank exports are rejected. Blank may mean a failed capture. |
| File metadata | One selected local .vhd/.vhdx file **on the chosen disk** | File identity (volume serial, file ID and creation timestamp), logical file length and OS-reported allocation. A nonexistent leaf or sharing violation returns unknown where information is unavailable. |

UTF-8 with or without BOM; maximum 8 MiB per input. Missing inputs are not inferred from another layer. Do not pass `docker system df -v` human tables, JSON arrays in place of row streams, aggregate multi-builder exports or a URL. Human aliases must be 1–72 ASCII letters, digits, dot, dash, underscore or colon. Do not put secrets or machine names in labels. Never set the same alias for two different engines.

### Safe offline rehearsal

In the extracted package, the files under `examples` contain synthetic evidence only:

```powershell
.\buildfootprint.exe snapshot --disk C:\ --scope trial --out trial.json --engine-json examples\engine-summary.jsonl --engine-id local-demo --buildx-json examples\buildx.jsonl --builder-id demo-builder
.\buildfootprint.exe diff --before examples\before.json --after examples\after.json --format json
```

This first command produces a **real local host** measurement paired with explicitly synthetic imported records. Use it to learn the input format, not to describe an actual build. For a fully synthetic rehearsal, use `demo`. BuildFootprint cannot attest the age, source or authenticity of imported data. Docker documentation describes exports for users who already know a local engine is awake. Do not run Docker/WSL solely to fill in an unknown value.

### Receipt and differences

See `examples/before.json` and `examples/after.json` for literal schema-1 examples. Unknown optional layers/measurements are null. Host `free_bytes` is available to the caller (not disk capacity). Numeric measurements are unsigned and at most signed-64-bit maximum. Use `captured_unix_ms` (host UTC epoch milliseconds) to order host observations, not as the source timestamp for an imported export. The comparison checks experiment scope, opaque local volume ID and live/synthetic origin; it additionally checks comparable per-layer identities. These are consistency checks, **not cryptographic evidence or hardware attestation**. Cloned volumes and reassigned aliases can still collide.

JSON diff contains a `rows` array: `key`, `measure`, `unit` (bytes or count), `before`, `after`, signed `change` or null, `note`. Values in HTML are rounded for readability (binary KiB/MiB/GiB). Use JSON for exact byte-level comparisons; the CLI summary image metric is approximate even when represented as an integer. Counts are never treated as bytes.
