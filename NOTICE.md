# Attribution and source provenance

The public source was extracted and modified on 2026-11-29. Source and notices are carried in this repository under GPL-3.0-or-later. The base upstream revision is [coindevv/Victory_RDNA1 976209a](https://github.com/coindevv/Victory_RDNA1/tree/976209a0c8b863e3443a3382dff5af99acf13c2b).

| Public module | Origin and modifications |
| --- | --- |
| `heap_ranges.rs` | V1.4 changes to `crates/victory-gpu/src/draw.rs`, layered on the V1.3 slot sweep, with the upstream `ByCopy` map and `AddressHash` from `host.rs`. Exposed a standalone range visitor and input checks for periodic partitions. |
| `compare_runs.rs` | KM-3X V1.2 `host/compare_runs.rs` carried into V1.4, with the upstream `CardSpan` data type from `shadow.rs`. Added standalone input validation. |
| `admission.rs` | Pure admission-limit calculation added to `host.rs` in V1.4. The pressure probes, fence handling and D3D12 submission code were left in the runtime. |

The V1.4 extraction uses the delivered delta over the recovered V1.3 snapshot `e55526304a9a385c074208a793d6f533fd0ec5cb`. The local V1.2 compare-planner snapshot is `510c48bd8d68f5483d044f3f20daa12c3ab60585`. The local snapshots are retained by the project separately.

- [Marvisak/VIctory](https://github.com/Marvisak/VIctory) originated the compatibility runtime and graphics backend.
- [DanShag/deVIant](https://github.com/DanShag/deVIant) contributed the portable compute mesh expansion and related rendering work to the inherited runtime.
- [ITzNomadic/VIctory](https://github.com/ITzNomadic/VIctory) and [coindevv/Victory_RDNA1](https://github.com/coindevv/Victory_RDNA1) brought up RDNA1 and added memory safeguards, lighting and input work.
- KM-3X developed the local changes with AI-assisted tooling and human testing.
