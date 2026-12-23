# Faster library scans

## Changes

- Network listings commit up to 128 entries together. Progress for indexed books follows a successful commit. Cancellation or an error rolls back the active batch. Earlier batches remain available for the next scan. Directory requests and remote artwork reads happen outside write transactions.
- A manual rescan builds a cover lookup once per network directory on demand. A full filename match takes precedence over a stem match. A generic cover applies only in a single-book directory. User-selected covers retain priority.
- Local scans group up to 32 lightweight imports per directory. A repeated fingerprint flushes pending entries before duplicate detection. Managed copies, relinks, artwork and startup imports retain individual writes. Unchanged paths receive generation updates in groups of up to 128.
- SQLite reuses prepared statements and an 8 MiB page cache target on the scan connection. Edition matching uses separate indexed lookups for identifiers and works. Newly imported books reuse parsed metadata.
- Existing checks for file changes, cancellation, managed copies and incomplete listings remain in place. No schema, file format or scan limit changed.

## Measurements

Median elapsed seconds across three runs per version on the same Windows x64 host using the Rust debug test profile. The baseline uses the scanner at `c5de0b8` with the same timed workloads. Each run starts with a fresh temporary WAL database. Timings cover catalog scan requests and exclude fixture creation.

| Workload | Before | Optimized | Time saved |
| --- | ---: | ---: | ---: |
| 15,489 network entries, first scan | 67.338 | 23.193 | 66% |
| Same entries, refresh | 3.162 | 0.462 | 85% |
| Same entries, manual rescan | 4.063 | 1.444 | 64% |
| 3,000 local files, first scan | 11.462 | 3.859 | 66% |
| Same files, refresh | 0.726 | 0.398 | 45% |
| Same files, manual rescan | 0.742 | 0.373 | 50% |

The network fixture supplies a simulated SMB listing with EPUB names and no previous cover requests. The local fixture writes small distinct text files. These measurements isolate catalog work. Real network latency, provider pagination, storage speed, large files and decoding artwork can dominate device timings. Physical Android and live server timings remain unmeasured.

## Reproduction and safeguards

From a PowerShell session on Windows, run the following command three times with the profile variable set. Each fixture prints initial scan, refresh and manual rescan times in that order. The regular suite uses 321 entries to cover multiple batches without performance thresholds.

```powershell
$env:STRIGIS_SCAN_PROFILE = '1'
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib scan_profile_ -- --test-threads=1 --nocapture
```

The tests also exercise removal and replacement, same-directory duplicates, injected database failures, retry after rollback, cover precedence and a single-book fallback. Existing tests cover interrupted Android content-provider imports, resumed scans, relinking and manually selected covers.

## Verification

All 100 native tests passed on Windows, including ignored tests. Rustfmt, Clippy with warnings denied, frontend type checking and the local documentation check passed. Windows x64 and Android ARM64 debug packages built successfully. The APK contains the freshly compiled ARM64 library, verified by comparing SHA-256 digests. The packages were not installed on a device.
