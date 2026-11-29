// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted on 2026-11-29 from KM-3X compare_runs.rs and upstream shadow.rs.
// See NOTICE.md for source revisions and attribution.

/// A comparison span with byte bounds, piece indexes and alignment skew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardSpan {
    pub from: u32,
    pub to: u32,
    pub first: u32,
    pub pieces: u32,
    pub skew: u32,
}

/// One planned comparison dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub range: usize,
    pub span: CardSpan,
    pub output: u32,
}

/// Try to extend the last dispatch within one shadow. The compare shader
/// reads whole pieces. Each range still keeps its own clipped byte extent
/// for the fetch and CPU merge. Pass the run count taken at the start of
/// this resource as irst_for_shadow. An invalid span or exhausted output
/// returns None without appending a dispatch.
pub fn reserve(
    output: &mut u32,
    limit: u32,
    runs: &mut Vec<Run>,
    range: usize,
    span: CardSpan,
    first_for_shadow: usize,
    join: bool,
) -> Option<u32> {
    if span.pieces == 0 || span.from >= span.to || first_for_shadow > runs.len() {
        return None;
    }
    span.first.checked_add(span.pieces)?;
    if join
        && runs.len() > first_for_shadow
        && let Some(last) = runs.last_mut()
        && last.span.skew == span.skew
        && span.first >= last.span.first
        && span.first <= last.span.first.checked_add(last.span.pieces)?
    {
        let offset = span.first - last.span.first;
        let end = last.output.checked_add(offset)?.checked_add(span.pieces)?;
        if end <= limit {
            last.span.pieces = last.span.pieces.max(offset + span.pieces);
            last.span.to = last.span.to.max(span.to);
            *output = (*output).max(end);
            return Some(last.output + offset);
        }
    }
    let at = *output;
    let end = at.checked_add(span.pieces)?;
    if end > limit {
        return None;
    }
    *output = end;
    runs.push(Run {
        range,
        span,
        output: at,
    });
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_reuse_results_only_within_the_same_shadow() {
        let span = |first, pieces| CardSpan {
            first,
            pieces,
            skew: 7,
            from: 0,
            to: 1,
        };
        let mut runs = Vec::new();
        let mut output = 10;
        assert_eq!(
            reserve(&mut output, 20, &mut runs, 0, span(4, 3), 0, true),
            Some(10)
        );
        assert_eq!(
            reserve(&mut output, 20, &mut runs, 1, span(6, 2), 0, true),
            Some(12)
        );
        assert_eq!(
            reserve(&mut output, 20, &mut runs, 2, span(9, 1), 0, true),
            Some(14)
        );
        assert_eq!(
            reserve(&mut output, 20, &mut runs, 3, span(9, 2), 2, true),
            Some(15)
        );
        assert_eq!(
            reserve(&mut output, 20, &mut runs, 4, span(10, 6), 2, true),
            None
        );
        assert_eq!(output, 17);
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].span.pieces, 4);
        assert_eq!(runs[1].span.pieces, 1);
        assert_eq!(runs[2].span.pieces, 2);
    }

    #[test]
    fn rejects_invalid_requests_without_consuming_output() {
        let mut output = 3;
        let mut runs = Vec::new();
        let valid = CardSpan {
            from: 0,
            to: 1,
            first: 7,
            pieces: 1,
            skew: 0,
        };
        for invalid in [
            CardSpan {
                first: u32::MAX,
                ..valid
            },
            CardSpan { pieces: 0, ..valid },
            CardSpan { to: 0, ..valid },
        ] {
            assert_eq!(
                reserve(&mut output, 8, &mut runs, 0, invalid, 0, true),
                None
            );
        }
        assert_eq!(reserve(&mut output, 8, &mut runs, 0, valid, 1, true), None);
        assert_eq!(reserve(&mut output, 3, &mut runs, 0, valid, 0, true), None);
        assert_eq!(output, 3);
        assert!(runs.is_empty());
    }
}
