# KM3X-RDNA1-Compatibility

[Português (Brasil)](README.pt-BR.md)

![KM-3X](https://img.shields.io/badge/KM--3X-v1.4.0--alpha-39FF14?labelColor=111111)

Experimental graphics compatibility and runtime optimization research for AMD RDNA1. This source alpha extracts CPU-side planning algorithms from the KM-3X V1.4 graphics runtime into a standalone Rust library.

| Component | What it does |
| --- | --- |
| Descriptor range index | Tracks the minimum and maximum byte offsets per backing allocation. It updates counted endpoints as bindless descriptor slots change. |
| Compare planner | Groups adjacent or overlapping compare requests and reuses output slots within a backing allocation. |
| Admission policy | Calculates an in-flight submission limit from a caller-supplied pressure signal. |

The private runtime investigated GPUs without native mesh shaders, D3D12 pipeline overhead and shared-memory pressure on a Ryzen 7 5700X with an RX 5700 XT (RDNA1, 8 GB VRAM), 16 GB system RAM and Windows/D3D12. Compute mesh expansion and initial RDNA1 support came from upstream. This crate contains CPU-side algorithms and synthetic tests. The public package has no title runner, shader translator, GPU integration or texture decoder.

## Build and test

Use Rust 1.88 or newer. The Windows MSVC target requires Visual Studio C++ Build Tools and a Windows SDK. Run from the checkout root.

```powershell
cargo build --release --locked --offline
cargo test --locked --offline
cargo fmt --check
cargo clippy --all-targets --locked --offline -- -D warnings
```

See the [synthetic CPU benchmark](benchmarks/README.md) and [validation results](docs/VALIDATION.md). Private-runtime results are historical. Gameplay performance, visual correctness and GPU queue behavior under real pressure remain unverified for this alpha.

## History and credits

V1.2 added compare planning and GPU instrumentation. V1.3 investigated descriptor sweeps, memory recovery and indirect draw overhead. V1.4 added an incremental range index, adaptive queue admission and suppression of repeated comparison bindings in the private runtime. The public extraction and documentation were prepared with AI-assisted tooling and reviewed against the local source and synthetic fixtures.

KM-3X builds on Marvisak/VIctory, DanShag/deVIant, ITzNomadic/VIctory and coindevv/Victory_RDNA1. See [NOTICE](NOTICE.md), [third-party licenses](THIRD_PARTY_LICENSES.md) and the [GPL license](LICENSE). This independent experimental project is unaffiliated with Rockstar Games.
