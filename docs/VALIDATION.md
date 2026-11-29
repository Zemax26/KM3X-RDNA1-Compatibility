# Validation

## Public extraction — reproduced on 2026-11-29

Windows 11 Pro x64 with Rust 1.98.1 and MSVC Build Tools. Test machine: AMD Ryzen 7 5700X and RX 5700 XT. The tests execute CPU code only.

| Check | Result |
| --- | --- |
| `cargo check --all-targets --locked --offline` and release build | Passed |
| `cargo test --locked --offline` | 4 unit tests passed. The ignored CPU microbenchmark ran separately and passed. |
| `cargo fmt --all --check` | Passed |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | Passed |
| `cargo tree --locked --offline` | The root crate is the only package. |
| GPU tests and gameplay | Outside the public crate's scope. |

Synthetic CPU microbenchmark, 96 samples per mode in the final run, after 16 warm-up rounds.

| Mode | P50 | P95 |
| --- | ---: | ---: |
| Full recomputation | 0.4332 ms | 0.6093 ms |
| Incremental index | 0.3318 ms | 0.4417 ms |

The envelopes matched on every round. This fixture measures range maintenance and recomputation in one workload. The timings varied between runs. The work includes scan validation specific to the public wrapper. It does not measure D3D12 commands, total frame time or VRAM.

## Private runtime — historical records

- V1.4 CPU index benchmark reported 0.3449/0.4176 ms P50/P95 for full recomputation and 0.2282/0.2894 ms for the index. That fixture used the private implementation.
- V1.4 records reported an offline release build and 369 passing `victory-gpu` tests. Historical RX 5700 XT fixtures covered indirect draws and compare grouping. The compare fixture used 192 versus 16 dispatches, with GPU medians of 0.0312 and 0.0208 ms. It did not isolate V1.4 binding suppression.
- The private V1.2 Memory Recovery gameplay session used legacy comparison. V1.4's delivery report marked gameplay validation pending. The public extraction cannot establish FPS, visual equivalence, OOM rates, VRAM savings or the behavior of relay drains in real transitions.
