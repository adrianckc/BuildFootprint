# BuildFootprint

**What changed on disk while my build ran?** A local Windows tool that records before/after storage receipts. It measures free space and, if selected, the host allocation of one VHD/VHDX file. Optional, already-exported Docker and Buildx evidence provides a different perspective. It does not start Docker, WSL or a VM.

**v1.0.0 Stable — offline scope** · portable Windows x64 · native GUI and CLI · local HTML/JSON · no administrator, install, background service, network calls or cleanup commands. [繁體中文（香港）](README.zh-HK.md)

## Start in two clicks

1. Unzip and double-click **Open BuildFootprint.cmd**. Choose an existing private workspace folder (where receipts will be saved), a scope/profile name and the local Windows drive or folder. Optionally supply a VHDX path or already-obtained Engine/Buildx exports. **Save profile** creates an immutable local profile; reuse it with **Load profile**.
2. Click **Start receipt**. Run your build yourself.
3. When it finishes, supply fresh optional exports (the UI clears the old import paths), then **Finish receipt**. Open `receipt.html` from the completed receipt folder. `share.html` and `share.json` omit local aliases and absolute timestamps; review the remaining usage numbers before sharing.

**History** lists receipts from the chosen workspace only. A manifest-present status is not a verification claim. **Verify receipt** checks exact SHA-256 hashes of the selected receipt files; it detects accidental changes or incomplete outputs, not authentication. To recover a baseline after closing/reopening the application, enter its receipt ID, click **Resume receipt**, supply fresh optional inputs and finish. Existing receipts and profiles are not overwritten. Older v0.1/v0.2 snapshots remain readable by diff; unsealed Preview baseline folders cannot silently migrate or resume. Keep the old Preview executable for any pending legacy receipt, or start a new Stable baseline. Use a new scope name or new output location to save edited profile settings.

The UI supports English and 繁中 switching, light/dark, native keyboard navigation and app zoom with DPI-scaled scrolling. Start with buildfootprint.exe gui --lang zh-HK --theme dark --zoom 150.

![Native Traditional Chinese dark interface](docs/native-stable-zh-hk.png)

No Docker required: open the bundled `sample-report.html` (modern API synthetic data) or `sample-legacy-report.html` (legacy synthetic data). The program neither runs your build nor changes the machine's storage configuration.

## CLI: the same measurement and reports

```powershell
.\buildfootprint.exe snapshot --disk C:\ --scope my-build --out before.json
# Run your own build normally.
.\buildfootprint.exe snapshot --disk C:\ --scope my-build --out after.json
.\buildfootprint.exe diff --before before.json --after after.json --format html --out receipt.html
.\buildfootprint.exe diff --before before.json --after after.json --format json --redact yes --out share.json
```

Use new filenames for each experiment. Missing optional layers are unknown, not zero. The diff's schema is 2; it reads both schema-1 and schema-2 snapshots. New JSON includes row status, capture window and read timestamps, not an authenticated export timestamp.

### Pick the evidence, not an entire machine

- **Host disk:** space available **to this user** on the selected volume. A negative change means less is available. Concurrent writes, quotas, updates, receipts and other programs can influence it.
- **VHDX metadata:** add `--vhd "D:\VMs\example.vhdx"` and `--disk D:\` for both snapshots. Only selected file metadata is read; no guest filesystem, virtual disk capacity or actual physical-device allocation is inferred. Sparse-file length and filesystem allocation can differ.
- **Docker Engine offline import:** add `--engine-json images.json --engine-id workstation-engine --engine-api 1.57 --engine-store containerd` using your own known local source. Accepts classic (v1.47-compatible), typed summaries (v1.52–1.57, including mixed legacy/typed responses) and rounded CLI Images exports. Declared version/store are user assertions; source differences disable cross-engine deltas. Typed image, container, volume and Engine cache rows remain separate.
- **Buildx offline import:** add `--buildx-json builder.jsonl --builder-id local-builder` to read existing JSON records exported from one selected local builder. Private and shared record-size sums remain separate. Buildx JSON CLI can emit rounded SI sizes; these are labelled approximate and cannot be compared as exact bytes. Existing aliases do not cryptographically prove stable builder identity.
- **Never add the rows** or treat the changes as verified by-build attribution or reclaimable disk space. Missing, changed source/scope or unavailable evidence remains visible.

You can validate an existing export without capturing host data:
```powershell
.\buildfootprint.exe engine-import --input examples\engine-modern.json --engine-id sample --engine-api 1.57 --engine-store containerd
.\buildfootprint.exe buildx-import --input examples\buildx.jsonl --builder-id sample
```

### Stable boundary: live collection is unsupported

No Docker/WSL command, connection, daemon discovery, engine start, bootstrap, guest content read or remote collection is implemented. The live-capture command fails closed: live collection is explicitly unsupported in this Stable offline release. Desktop status alone cannot establish that a VM and builder are awake. This avoids accidental wake-ups and daemon or context changes. Only import evidence you obtained from an already-running local source; BuildFootprint cannot verify source, freshness or completeness. See [formats](docs/FORMATS.md) and [upgrade roadmap](docs/UPGRADE-ROADMAP.md).

## Receipt integrity and safe comparison

Each new GUI receipt records BASELINE.sha256 over its profile and before snapshot. Successful Finish writes RECEIPT.sha256 over seven fixed members. Verify receipt or buildfootprint.exe verify-receipt --receipt PATH checks integrity read-only. Missing, legacy or changed evidence is explicitly refused; anyone able to alter a local folder can recompute hashes, so these are not signatures or proof of authenticity.


Profile files contain the selected paths and aliases. Snapshots contain local volume/file identifiers, alias and measurement times; neither is encrypted or anonymized by default. Choose a private workspace, not a shared directory. Redacted HTML/JSON omit path/volume/file IDs, aliases and absolute times but still reveal usage and deltas. Do not share raw Docker exports: they may contain tags, names or descriptions. The app extracts specific metrics and never stores the raw export in the receipt.

Use a stable experiment, volume, file and source. Before/after intervals cannot overlap; different source types or declared API/store versions are not silently combined. A data import timestamp tells when BuildFootprint read the file, **not when Docker produced its contents**. Ordinary local paths are supported; symlink, reparse, UNC, network drive and device paths are refused. Do not use attacker-controlled or concurrently modified workspace directories.

## Build & verify

Stable Rust 1.101.0, Cargo and Visual Studio Build Tools on Windows. No runtime Docker/Python requirement.

```text
cargo fmt --all --check
cargo clippy --all-targets --locked --jobs 2 -- -D warnings
cargo test --locked --jobs 2
cargo build --release --locked --jobs 2
python scripts/verify.py
python scripts/check_receipt_integrity.py
python scripts/check_native_gui.py  # Windows only
python scripts/check_native_ui.py   # Windows only
```

Linux supports offline import, diff and demo; native capture/GUI is Windows-only. Tagged v0.2.0 independently exercised real Linux Engine API 1.47, 1.52, 1.54, CLI and selected Buildx records in an isolated hosted Linux test; Stable CI retains that test. Live Windows Docker Desktop/WSL capture is unsupported and not tested. See [validation and limits](docs/VALIDATION.md) and [research](docs/RESEARCH.md). The Windows executable is unsigned. License: [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
