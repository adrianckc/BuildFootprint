# Changelog

## 1.0.0 Stable — offline scope

- Native bilingual English/Traditional Chinese GUI, light/dark, keyboard navigation, app zoom and DPI-scaled scrolling.
- Fixed-member SHA-256 baseline and complete receipt manifests; portable read-only verification; explicit refusal of changed, incomplete or legacy unsealed receipts. Not signatures.
- Retain Engine API 1.47–1.57 documented-format and rounded Buildx offline imports, exact/approximate boundaries, old snapshot reading, and tested host/VHD metadata.
- Live Windows Docker/WSL capture explicitly unsupported; no daemon startup, remote collection, guest contents, cleanup or network.
- Expanded native UI, independent integrity and portable package verification.

## 0.2.0 Preview

- Offline Engine API schema upgrade for v1.52 transitional and v1.53–1.57 typed summaries; classic v1.47-compatible and rounded CLI inputs retained.
- Source declaration / mismatch and capture-window checks; schema-1 inputs supported, schema-2 receipts; strict duplicate-key and numeric validation.
- Native Win32 Start/Finish, local save/load profiles, history and resume; separate redacted HTML/JSON.
- Portable standalone Engine and Buildx import validation. Live collection intentionally blocked until real backend safety tests.
- Updated independent Windows checks, GUI/HTML smoke, compatibility fixtures, documentation and performance evidence.

## 0.1.0 Preview

- Native local volume and metadata-only VHD/VHDX snapshots on Windows; OS-reported allocation separate from logical file length.
- Offline imports for Docker Engine system disk-usage JSON, rounded CLI image summaries and selected Buildx records.
- Scope-aware diffs as text, JSON or standalone HTML; bilingual documentation; dual MIT/Apache-2.0 license.
