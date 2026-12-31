# v0.2.0 Preview: validation and limits

Local Windows x64 acceptance on 2026-12-31 (Hong Kong); Rust 1.101.0 (locked dependencies, offline build). User-owned scratch files and synthetic Docker evidence only, no real Docker/WSL calls or environment changes.

| Gate | Local evidence |
|---|---|
| Rust logic, formatting and Clippy | 20/20 tests passed; `cargo fmt --check` and Clippy all-targets with warnings-as-errors. Includes API v1.52 transition, modern shape, legacy schema, active/total constraints, null/sentinel, source mismatch, strict duplicate keys, future version refusal, redaction, and explicit live guard. |
| Independent CLI | 26 subprocess invocations verified by Python's fixed oracle: original schema-1 diff remains correct, modern/transition JSON imports, Buildx import, source conflict, output no-overwrite, live-blocked, host and sparse file cases. |
| Native Windows | Selected host volume available-to-caller counter agrees with independent Python disk usage within concurrent-write tolerance. Ordinary synthetic VHDX-named file append +65,536 bytes matches file length change; actual sparse scratch file logical 4 MiB has smaller allocation matching independent GetCompressedFileSizeW result. These are file metadata tests, not a mounted guest test. |
| Actual Win32 GUI | Launched real executable; targeted its own controls through Win32 messages. Save profile and no-overwrite guard; Start receipt; clear imports; close/reopen; History and Resume; reject altered profile; Finish with fresh imports; independent +65,536 VHD file bytes and +12,345 modern image reported bytes; redacted output excludes scope/aliases/absolute time; double Finish refuses to overwrite. No external programs/Docker invoked by the tool. |
| Offline HTML | Existing Edge, clean temporary offline context at 1200 and 390 px, 5 sections and 22 rows, visible signed change; no document overflow or external requests; details section accessible. [Synthetic report screenshot](sample-receipt.png). |
| Performance | 25 local process invocations per mode, on the test machine; includes process startup and for snapshots JSON writing. Host-only median 16.23 ms / p95 17.13 ms. Host plus 5,000 synthetic Buildx records (265,281-byte fixture) and modern synthetic Engine import: 20.04 / 23.29 ms. HTML report: 14.72 / 16.09 ms. Not a claim about Docker query performance or another machine. |

## What was not tested

- No live Engine/Buildx/WSL tests were run on the development Windows PC; no real/locked VHD or Desktop Resource Saver validation. The local API examples are documentation-derived synthetic fixtures. No automatic live adapter shipped; `live-capture` intentionally refuses. No claim of per-build causality or disk savings.
- No special deduplicated/virtualized storage physical-block accounting; Windows file metadata only.
- Native GUI tested through actual controls on Windows, not a full screen-reader, high-DPI or every Windows-version accessibility audit.
- No signed Windows binary.

Included CI pins checkout and Rust toolchain and runs fmt, Clippy, Rust tests and independent CLI on Windows/Linux; Windows also runs the native GUI smoke. Linux supports offline import/diff/demo only. The dedicated hosted Linux smoke additionally exercises the already-installed local Docker Engine with a scratch synthetic image and validates real exported API/CLI/Buildx records using independent Python oracles against the offline importer. It refuses execution outside GitHub-hosted Linux. See [hosted test design](HOSTED-DOCKER-TEST.md). Absence of a suitable runtime is a reported gate failure, not a pass. A hosted result cannot validate Windows live capture or WSL. The workflow is a test definition, not proof it ran successfully. Check the Actions run for the exact commit.

## Reproduction and integrity

```text
cargo test --locked --jobs 2
cargo build --release --locked --jobs 2
python scripts/verify.py
python scripts/check_native_gui.py   # Windows
python scripts/benchmark.py          # Windows, wall time
```

`scripts/check_report.py` optionally validates HTML in an already installed Chromium browser explicitly selected by the operator. `scripts/package.py` assembles an allow-listed release ZIP, verifies its member hashes and CRC, and writes SHA-256 sidecar and internal manifest. Preview does not claim code signing. Check ZIP digest when downloading; it is integrity evidence, not publisher authentication.

Hosted Linux real Docker CLI exposed rounded SI Buildx Size strings (upstream v0.39.1); the new independent regression rejects unsupported units and separates approximate totals. Real hosted results must be checked against the exact CI commit. Windows Docker Desktop/WSL live support remains untested.
