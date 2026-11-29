# Synthetic CPU microbenchmark

Run the release-mode test with:

```powershell
cargo test --release --locked --offline km3x_heap_span_index_cost -- --ignored --nocapture
```

The fixture populates 72,000 synthetic slots over 4,400 resources and changes 256 slots per round. It runs 16 warm-up rounds and 96 measured rounds. Each round checks the indexed envelopes against a full recomputation. Output is in milliseconds. The public wrapper validates the scan partition, so its timing includes this work. The scenario measures CPU-side slot and range management.
