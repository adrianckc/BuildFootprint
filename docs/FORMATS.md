# Evidence contracts (schema 2)

BuildFootprint reads schema 1 and 2 snapshots. A schema 2 snapshot has the same scope, origin, disk/file identities, available host bytes and optional engine/builder observations as schema 1. It adds optional `window_start_ms`, `engine_read_ms` and `builder_read_ms`; `captured_unix_ms` is capture completion. A file read timestamp does **not** authenticate export time. Clocks and observation windows must be ordered. Imported fields may not come from different periods or machines; aliases are operator assertions.

## Offline format adapters

Use already-existing, recently obtained, unfiltered local reports from sources that you personally know are awake and selected. The tool does not run Docker. Only selected metrics are retained.

| Input | Accepted | Output |
|---|---|---|
| Classic Engine API object | `LayersSize` bytes; optional `Images[].SharedSize`, compatible with v1.47 | Engine layer bytes, image count, count reporting shared bytes. Duplicate shared layer sizes are not summed. |
| Transitional v1.52 | `ImageUsage`, `ContainerUsage`, `VolumeUsage`, `BuildCacheUsage` plus optional legacy fields | Typed usage takes precedence; legacy fields are ignored, not added or substituted. |
| Modern v1.53–1.57 | Same typed usage objects, with or without legacy fields; `TotalSize`, `TotalCount`, `ActiveCount` optional per object | Twelve independent aggregate rows. A missing object or field is null, not zero. `Reclaimable` and `Items` contents are not retained. |
| Engine CLI JSON rows | Existing UTF-8 output of `docker system df --format '{{json .}}'`, Images row with SI Size, optional TotalCount | Rounded approximate image bytes, separate from API measurements. |
| Buildx JSON stream | Existing complete NDJSON export of `docker buildx du --format=json` for one builder. Unique ID, unsigned byte size/digit-string or supported rounded SI Size string, Boolean Shared. | Counts and separate private/shared record-size sums; raw records discarded. Empty export is ambiguous and refused. |

The official [v1.57 typed schema](https://docs.docker.com/reference/api/engine/version/v1.57/operations/SystemDataUsage/) is used for modern fields. Fixtures are independently derived from the documented shape, not samples of a real Docker Desktop run. Source declarations `--engine-api 1.47 ... 1.57` or `cli` and `--engine-store classic|containerd|windowsfilter|unknown` must be supplied together. Actual Moby Docker v29.4.2 can retain legacy fields alongside the typed summaries even after 1.52 (see [implementation](https://github.com/moby/moby/blob/docker-v29.4.2/daemon/server/router/system/system_routes.go)); typed representation takes priority across 1.52–1.57. A classic-only response declared as 1.53 or later is still incompatible. A declaration conflicts with a newer/older unsupported shape when validation detects a version mismatch. The tool doesn't negotiate an API version or check the store. Same declared kind/version/store is required if either capture declared them; if neither did, comparison is by kind and alias only, and cannot prove identity.

JSON imports have an 8 MiB size limit. Duplicate key/record IDs, overflow, unsupported format/unit, invalid relationships (active > total), incompatible declarations and invalid scope are refused. Null, missing and signed sentinel -1 for documented Engine counters are unknown. Exact nonnegative metrics fit signed 64-bit storage. Host available bytes and VHD bytes are measured directly via Windows APIs; VHD allocation is not storage-device blocks. Relative local paths use the process working directory; absolute paths are recommended for saved profiles.

## Receipts and sharing

Each JSON diff row has key, measure, unit, before, after, signed change or null, note, and status (`observed`, `missing`, `conflicting_scope_or_source`). Changes are temporal observations, not causal allocation to a build. New modern rows coexist with classic rows and Buildx rows; never sum cross-layer measurements. JSON values are byte counts unless specifically marked count; HTML display is rounded to KiB/MiB/GiB. CLI image metrics and Buildx human-unit Size metrics are approximate on input. Buildx snapshot rounded=true marks such totals and exact-vs-rounded byte differences are not comparable. [Buildx v0.39.1 upstream implementation](https://github.com/docker/buildx/blob/v0.39.1/commands/diskusage.go) formats Size with units.HumanSize, even in JSON.

GUI profile names are local aliases. The specified workspace contains immutable `profile-NAME.json` and `receipt-TIME-NAME` directories. A baseline directory contains profile + before snapshot; completed receipts contain after snapshot, private HTML and redacted HTML/JSON. A failure can leave a partial receipt; existing files remain preserved. Do not use the partial receipt as completed. History lists up to 80 receipts from a deliberately selected workspace (too-large directories are refused); it is a convenience list, not forensic attestation. Report rendering is offline, with no external assets. Redacted mode omits local aliases, exact times and path/volume/file identity, but does not erase measurement values.

Examples under `examples` are synthetic. Using synthetic Engine imports with native host capture rehearses the file format and **does not establish actual Docker data**.
