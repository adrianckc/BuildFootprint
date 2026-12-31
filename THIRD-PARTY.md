# Third-party notices

BuildFootprint's original source is licensed under MIT OR Apache-2.0. The locked Rust dependencies keep their own licenses. This folder includes their copyright notices and full license text from the exact vendored source distributions used at build time, including proc-macro build dependencies. See [third-party](third-party) and [Cargo.lock](Cargo.lock) in the source repository.

The Windows executable includes Rust standard library components. Rust standard library is primarily distributed under MIT OR Apache-2.0; see [Rust copyright and third-party licenses](https://github.com/rust-lang/rust/blob/master/COPYRIGHT.md). Docker and Windows are third-party products. No Docker binary, WSL distribution, telemetry agent or runtime service is bundled.

Stable receipt SHA-256 uses pinned sha2 0.11.3 and its locked supporting crates. Their license files are included under third-party. Hashes are not code signing.
