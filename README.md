# BuildFootprint

**What changed on disk while my build ran?** A local Windows tool that takes a before/after storage receipt. It measures free space and, if selected, the host allocation of one VHD/VHDX file without starting Docker, WSL or a VM. Optional **existing** Docker and Buildx reports add a different perspective.

**v0.1.0 Preview** · portable Windows x64 CLI · local HTML & JSON · no administrator, install, background service, network calls or cleanup commands. [繁體中文（香港）](README.zh-HK.md)

## Try without Docker

Unzip the Windows release. Open **sample-report.html** to preview an offline report with synthetic data. In PowerShell, from the extracted directory:

```powershell
.\buildfootprint.exe snapshot --disk C:\ --scope my-build --out before.json
# Run your own build normally.
.\buildfootprint.exe snapshot --disk C:\ --scope my-build --out after.json
.\buildfootprint.exe diff --before before.json --after after.json --format html --out receipt.html
```

Open `receipt.html` yourself. With no exports or VHD selected, a valid result has a measured **host** delta and **unknown** values for the other layers. Output filenames must be new. Use different names for a new build. You can preview a synthetic result with `buildfootprint demo` or emit machine-readable differences with `--format json`.

### Pick the evidence, not an entire machine

- **Host disk:** space available **to this user** on the chosen Windows volume. A negative change means *less* space is available. Other programs, quotas, updates and the receipt files themselves can change it.
- **Selected VHDX:** add `--vhd "D:\VMs\example.vhdx"` and choose `--disk D:\` for both captures. It examines one explicitly named local file's metadata, not guest contents. **File length** is not the guest's virtual capacity. **Filesystem allocation** can differ from length, particularly for a sparse file. It is not a claim about physical device-level blocks. An unavailable or replaced file has no comparable change.
- **Docker Engine (optional import):** add `--engine-json path\to\images.jsonl --engine-id workstation-engine`. Supports the Images row from an already saved `docker system df --format '{{json .}}'` report, or the classic Engine API `GET /v1.47/system/df` object. CLI size is rounded; use the approximate row, not the exact API row. Never sums per-image shared layers.
- **Buildx (optional import):** add `--buildx-json path\to\builder.jsonl --builder-id local-builder`. Accepts existing `docker buildx du --format=json` exports. Private and shared record-size sums stay separate. Shared bytes can also appear in image storage.
- **Never add the rows.** The host sees a file; a VM sees a filesystem; an engine sees layers; a builder sees records. They overlap. A before/after change is *not proof a specific build caused it*. No cleanup savings or performance gains are estimated.

No probes, Docker CLI calls, WSL invocations, automatic scanning or file-content reads on VHDs. **Docker data is never obtained automatically.** Offline import avoids waking an idle VM or accidentally querying a remote daemon. Only supply recently obtained evidence from the already running **local** engine and builder you intend; the tool cannot authenticate the source, freshness or completeness of an imported file. See [formats and examples](docs/FORMATS.md).

## Inspect a result

Each row shows before, after and signed change (`after - before`). Missing, unequal or incompatible scopes give `unknown`, not zero. The report won't compare different experiments, host volumes, live vs synthetic data, or reversed timestamps. Engine/Builder alias changes and VHD replacement disable only their respective deltas. A negative change in VHD length or cache does not necessarily return that space to the host.

JSON snapshots are private by default in the sense that this tool never transmits them; **they are not encrypted or access-controlled by this app**. They include the experiment and chosen engine/builder aliases, local volume/file identifiers and usage. Don’t use confidential labels. HTML receipts omit volume/file identifiers, image names, tags, record IDs and paths, but still show scope, size and timestamps. Review before sharing.

## Build & verify

Stable Rust with Cargo; use Visual Studio Build Tools on Windows. No runtime Docker/Python requirement. Source includes a locked dependency graph.

```text
cargo test --locked --jobs 2
cargo build --release --locked --jobs 2
python scripts/verify.py
```

Python 3 is only for independent black-box acceptance. Native snapshots are Windows-only. On Linux, source builds support `diff` and `demo`; no host capture is claimed. See [scope/research](docs/RESEARCH.md) and [validation and limitations](docs/VALIDATION.md). The Preview is unsigned. License: [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
