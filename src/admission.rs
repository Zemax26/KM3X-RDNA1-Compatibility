// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted on 2026-11-29 from KM-3X V1.4 host.rs.
// See NOTICE.md for source revisions and attribution.

/// Computes the V1.4 queue-admission limit from caller-supplied pressure.
/// The caller owns fence waits, draining and all pressure telemetry.
pub fn adaptive_late_limit(limit: usize, enabled: bool, pressured: bool) -> usize {
    if !enabled {
        return limit;
    }
    if pressured { 1 } else { limit.min(24) }
}

#[cfg(test)]
#[test]
fn adaptive_admission_preserves_the_configured_limit_and_drains_under_pressure() {
    assert_eq!(adaptive_late_limit(256, false, true), 256);
    assert_eq!(adaptive_late_limit(256, true, false), 24);
    assert_eq!(adaptive_late_limit(8, true, false), 8);
    assert_eq!(adaptive_late_limit(256, true, true), 1);
}
