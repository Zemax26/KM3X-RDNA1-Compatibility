//! CPU-side graphics scheduling primitives extracted from KM-3X.
#![forbid(unsafe_code)]

pub mod admission;
pub mod compare_runs;
pub mod heap_ranges;
