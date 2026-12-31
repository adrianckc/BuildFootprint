# v1.0.0 Stable — offline scope: acceptance and boundaries

Local Windows x64 validation on 2026-12-31 (Hong Kong), Rust 1.101.0, locked dependencies, isolated offline build cache, synthetic inputs only. The supported Stable product does not contain a live Docker/WSL collector; live-capture explicitly refuses. No user Docker/WSL query, service start, installation, guest file or cleanup operation occurred.

## Verified baseline and actual engine data

The published v0.2.0 Windows portable ZIP (SHA-256 8d0e4992cca3fb8468a3540c2efaccab6eaf6a8e2dbc84a35349cfaa51de61ff) was acquired by the coordinating release workflow, independently hash-checked, extracted to a fresh scratch folder and exercised. 29 CLI subprocess tests and native original GUI workflow passed on that extracted executable.

The tagged v0.2.0 source independently passed [GitHub hosted Linux run 52914143956](https://github.com/adrianckc/BuildFootprint/actions/runs/52914143956) against real local Docker Engine API 1.47, 1.52 and 1.54 before and after a disposable 32 MiB scratch fixture build; actual rounded CLI image output, genuinely empty pre-build Buildx refusal and four post-build real Buildx records passed. That evidence applies to the offline imported formats, not Windows live capture. Stable CI retains this independent hosted gate and Windows/Linux checks; do not substitute previous-run results for the Stable commit's actual Actions conclusion.

## Stable candidate actual local acceptance

| Gate | Evidence |
|---|---|
| Rust and build | 23/23 Rust tests with SHA-256 standard known vectors, rounded/exact Buildx scope, legacy/typed source and DPI-layout math. Locked release build; rustfmt check and all-target warnings-as-errors Clippy passed. |
| Independent CLI | 30 Windows subprocess checks: schema-1/2 legacy comparisons, current typed/mixed and rounded imports, missing vs zero, source conflicts, output no-overwrite, live refusal and native file measurements. |
| Native Windows | Host available-to-caller bytes compared with independent disk-usage query within concurrent-write tolerance; regular scratch VHDX-named file +65,536-byte append matched exact file-length change; native 4 MiB sparse scratch file logical length/allocation checked independently with Win32 GetCompressedFileSizeW. Not a mounted guest test. |
| Integrity | Independent Python hashlib generated fixed-member SHA-256 manifests; baseline/complete passes, old/unsealed refusal, altered baseline/complete report detection, extra manifest entries rejected, unrelated files ignored and read-only verification checked. Local hashes are not signatures, provenance, or tamper-proof evidence. |
| Actual native workflow | Win32 own-window controls invoked: save and refuse overwrite, start, fresh-export input clearing, close/reopen, history/resume, altered profile and altered baseline refusal, finish, independent +65,536 VHD length and +12,345 Engine reported bytes, redacted output, manifest hashes independently recomputed, Verify button success, refusal of modified share report, unchanged evidence on failed check, duplicate Finish refusal. |
| Native UI | Actual 21-tab order, standard button Space activation, EN/Traditional Chinese language switch, real own-window PrintWindow pixel checks for light/dark themes and theme repaint; at effective monitor DPI 96, zoom 100% / 150% measured edit size 585x24 / 878x36 px. No display settings changed. Pure layout unit cases covered 96/144/192 DPI and small-work-area bounds. Multiple physical DPI monitors and full screen-reader certification not tested. |
| Offline HTML | Existing Edge clean offline context: 1200 and 390 px each in light and dark; five tables/22 observations, signed delta, disclosure interaction, no document overflow or external resource requests. [Synthetic report screenshot](sample-receipt.png). |
| Local performance | 25 invocations per mode: host-only median 19.68 ms / p95 23.53 ms; host plus 5,000 synthetic Buildx records and typed Engine data median 22.99 / p95 29.82 ms; HTML report median 18.75 / p95 20.84 ms. Includes process startup and snapshot file writing; no claim about live Docker query performance or another machine. |

[Native Chinese dark receipt application](native-stable-zh-hk.png): actual target window image (no unrelated desktop capture, generic empty inputs), 150% app zoom at effective DPI 96. Vertical scrolling is used when the viewport is smaller than content. Native label translation is bilingual; technical error strings, exported HTML and JSON schema retain original English identifiers.

## Supported contract and what is not promised

- Windows x64 offline host/VHD metadata and local receipt UI; Linux portable import/diff/demo/integrity verification. Not a full hardware or storage-level accounting tool. The virtual disk itself is not mounted or parsed.
- Real Windows Docker Desktop, live WSL, VM wake behavior, remote queries and live collector are **not supported**, not beta features or hidden switches. Real Linux smoke captures source exports solely in the disposable CI environment; no daemon connections in the shipped product.
- Hash verification detects content mismatch relative to saved local manifests; it cannot prove who created files or protect against someone who changes files and recomputes manifests. Old Preview baselines have no manifest and are not silently certified or migrated. Retain old versions if pending legacy workflows require them; old JSON snapshots remain diff inputs. User-approved release SHA/attestation checks package integrity, not Windows code signing.
- Original outputs and unsupported cases remain preserved. No compaction, pruning or deletion. Observe source-specific counter change only; no cross-scope total, causal attribution or reclaimed-byte estimate. Windows executable unsigned.

## Reproduction

Run locked Rust tests and release build, scripts/verify.py, scripts/check_receipt_integrity.py, scripts/check_native_gui.py and scripts/check_native_ui.py on Windows. The hosted Linux smoke is strictly guard-limited to GitHub-hosted Linux and uses an already-installed local daemon; scripts/check_hosted_docker.py --self-test only tests independent synthetic oracles. scripts/check_report.py optionally validates a static local report in an explicitly selected installed browser. scripts/benchmark.py measures the native CLI wall-time only.

Release packaging uses a narrow file allowlist, bundled dependency notices and SHA-256/CRC/member manifest verification; scripts/verify_portable.py validates independently. The build workflow packages only the authorized candidate branch and main after verification; stable publication requires green CI for that commit.
