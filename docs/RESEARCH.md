# Why a receipt instead of a monitor?

A developer completes a build, sees less free space and asks: “What changed while it ran?” A single live graph cannot separate a Windows volume, a sparse virtual disk file, image layers and one builder's cache. Those layers can reference the same storage. Desktop disk-usage views and CLI counters are useful; they answer different questions and cannot establish causality.

| Primary source | Product decision |
|---|---|
| [Microsoft: WSL disk space](https://learn.microsoft.com/en-us/windows/wsl/disk-space) | WSL 2 virtual capacity, host-file length, and host allocation are different. Inspect metadata only; do not launch a guest to read its free space. |
| [Microsoft: GetDiskFreeSpaceExW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdiskfreespaceexw) | Use the available-to-caller counter; do not confuse quota-limited available space with device capacity. |
| [Microsoft: FILE_STANDARD_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_standard_info) and [FILE_COMPRESSION_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_compression_info) | Read the regular-file allocation or the sparse/compressed file's OS-reported storage through a metadata-only shared handle. Never mount, parse or read VHD contents. |
| [Docker: system df](https://docs.docker.com/reference/cli/docker/system/df/) and [Engine API v1.47](https://docs.docker.com/reference/api/engine/version/v1.47/) | Distinguish aggregate layer metrics from per-image shared and unique data; keep rounded CLI sizes separate. |
| [Docker: buildx du](https://docs.docker.com/reference/cli/docker/buildx/du/) | A shared cache record can overlap image storage. Import the selected builder separately. Reclaimable labels are not host savings. |
| [Docker Desktop Resource Saver](https://docs.docker.com/desktop/use-desktop/resource-saver/) | A daemon command may have side effects on an idle backend. An offline importer avoids the need to infer whether a VM is awake. |

**Differentiation, not a novelty claim:** Task Manager and developer status overlays are good for continuous load; Docker Desktop and Buildx understand their own data. BuildFootprint is the non-resident before/after receipt that keeps scopes and unknowns visible, works with no daemon and produces a small offline report. No proven speedup, unique invention, reclaimable-space estimate or per-build attribution is claimed. Preview success is measured by correct contrasts and noninvasive behavior, not by a headline benchmark.

**Where it cannot answer:** simultaneous builds, Windows Update, antivirus, copying files or unrelated writes on the same volume; inaccessible VHD; exports captured at another time; Docker storage on another volume; guest free space; builder records shared with other resources; thin provisioning, deduplication and storage array behavior below the local filesystem.
