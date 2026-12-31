# v0.1.0 Preview: validation and boundaries

Local Windows x64 acceptance, 2026-12-31 (Hong Kong); Rust 1.101.0 release build, locked dependencies, offline build cache. No Docker, WSL or production/private container state used in acceptance. No game, build or service was stopped.

| Gate | Local evidence |
|---|---|
| Rust logic, formatting and lint | 14 tests passed; cargo fmt and Clippy (all targets, warnings treated as errors). Covers identity, foreign schemas, bad records, duplicates, overflow, zero vs unknown, rounded vs exact data and concurrent changes. |
| Independent black-box acceptance | 20 CLI invocations including the native sparse fixture on the tested volume. Expected numbers are fixed in Python, not read from Rust. No destructive commands exist; unknown commands fail; new outputs cannot overwrite. |
| Native Windows evidence | Measured available host disk bytes; independently compared with Python’s disk-usage query with tolerance for concurrent writes. Read metadata of one regular synthetic VHDX-named file, appended 65,536 bytes, observed exactly +65,536 logical bytes. Missing file produced unknown. |
| Actual sparse allocation | Marked a scratch file sparse using the OS, set its logical length to 4 MiB, and compared BuildFootprint's reported allocation to a separate Win32 GetCompressedFileSizeW query. Allocation matched and was smaller than the logical length. |
| Existing Docker/Buildx report handling | Synthetic API JSON, CLI summary JSON rows and Buildx JSON records. Verified exact vs rounded storage, visible record count, no double counting of shared image bytes, and no retained raw tags/paths/descriptions. |
| Independent receipt | Synthetic expected host -768 MiB, VHD file length +512 MiB, VHD allocation +512 MiB, Engine layers +256 MiB, selected builder private +128 MiB and shared +128 MiB. **Do not combine these changes.** A separate case changes only host free space with unchanged VHD/Engine/Buildx, to guard against causal claims. |
| User-facing report | Headless installed Edge, clean temporary profile with offline browser context: 1200 px and 390 px. Both displayed four tables and ten rows, the signed delta and interactive details. No document overflow or external resource requests. [Synthetic desktop screenshot](sample-receipt.png). |

**Not tested live:** installed WSL distributions, real busy/locked VHDs, Docker Desktop Engine, Buildx builders, ReFS/deduplicated or unusual layered storage. File metadata tests are not a booted guest test. No claimed engine freshness, attribution, shrink/reclaim amount or operation speedup. Windows executable is not code-signed. No GUI installer or live tray monitor. The native Windows CLI opens no UI; the interactive artifact is a static HTML report.

**CI:** included workflow runs the locked test/build and independent CLI acceptance on Windows and Linux. Linux intentionally supports only offline diff/demo. Presence of the workflow is not a claim the remote gate has passed; consult the repository's Actions run for the commit you download.

Reproduce using README commands. `scripts/check_report.py` is optional: use an already installed Playwright and explicitly selected compatible Chromium executable. `scripts/package.py` assembles an allow-listed portable ZIP, verifies ZIP CRCs and byte-identical members, and writes a sidecar SHA-256 checksum and internal content manifest. Verify a downloaded asset against the published sidecar. These integrity checks are not publisher authentication.
