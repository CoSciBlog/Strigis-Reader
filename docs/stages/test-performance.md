# Faster regression tests

2026-12-24 · branch `codex/faster-test-runs`

The [test guide](../TESTING.md) covers the new `pnpm test:app` command, focused browser reruns and serial troubleshooting. Playwright distributes individual cases, including the long reader file. Rust retains the ignored scale and loopback tests. The runner reports each suite and waits for both even on failure. Five scheduler tests check worker limits, ordering, timing output and failure propagation.

## Local comparison

On one Windows x64 machine with 16 available logical processors, both runs used the same beta.35 frontend build and a warm Cargo target directory. Measurements include process startup and any incremental Rust compilation. They exclude the common frontend build, unit tests and packaging.

| Execution | Browser | Native | Wall time |
| --- | ---: | ---: | ---: |
| Previous, sequential suites with three browser workers and one Rust thread | 163.2 s | 74.7 s | 237.9 s |
| Concurrent suites with six browser workers and four Rust threads | 103.3 s | 65.7 s | 103.5 s |

Both runs passed 231 Edge cases and 100 Rust tests. One desktop-only case was skipped in the phone project. The combined run took about 56% less time in this comparison. Timing varies with hardware, caches and background load. This is a single local comparison, with no speed threshold for CI.

Validation now runs fast checks before Android compilation, type-checks through the frontend build and cancels superseded branch runs. Tag runs are exempt from cancellation. Machines with fewer than six logical processors run one suite after the other. On memory-constrained hosts use `pnpm test:app --serial`.
