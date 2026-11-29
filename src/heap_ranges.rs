// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted on 2026-11-29 from VIctory/KM-3X draw.rs and upstream host.rs.
// See NOTICE.md for source revisions and attribution.

pub(crate) type ByCopy<T> =
    std::collections::HashMap<usize, T, std::hash::BuildHasherDefault<AddressHash>>;

/// A hash for addresses of ours: the bits that tell them apart, spread. The
/// tables it serves are asked 40,000 times a frame, and hold no one's keys
/// but our own.
#[derive(Default)]
pub(crate) struct AddressHash(u64);

impl std::hash::Hasher for AddressHash {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_usize(usize::from(b));
        }
    }
    fn write_usize(&mut self, n: usize) {
        let h = (self.0.rotate_left(5) ^ n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = h ^ (h >> 32);
    }
    fn write_u64(&mut self, n: u64) {
        self.write_usize(n as usize);
    }
    fn write_u32(&mut self, n: u32) {
        self.write_usize(n as usize);
    }
}

/// A resource identity and the endpoints of a byte interval.
pub type SlotRange<T> = (std::sync::Arc<T>, u64, u64);

struct SpanGroup<T> {
    range: SlotRange<T>,
    starts: std::collections::BTreeMap<u64, usize>,
    ends: std::collections::BTreeMap<u64, usize>,
}

fn remove_endpoint(points: &mut std::collections::BTreeMap<u64, usize>, point: u64) {
    let std::collections::btree_map::Entry::Occupied(mut entry) = points.entry(point) else {
        unreachable!("a bound slot's endpoint must be indexed");
    };
    *entry.get_mut() -= 1;
    if *entry.get() == 0 {
        entry.remove();
    }
}

/// Tracks buffer views by slot. Indexed mode maintains the envelope per resource.
pub struct HeapRanges<T> {
    slots: Vec<Option<SlotRange<T>>>,
    groups: Option<ByCopy<SpanGroup<T>>>,
    views: u32,
}

impl<T> HeapRanges<T> {
    /// Choose incremental indexing or recomputation when spans are read.
    pub fn new(indexed: bool) -> Self {
        Self {
            slots: Vec::new(),
            groups: indexed.then(Default::default),
            views: 0,
        }
    }

    /// Removes all bindings and releases tracked resource references.
    pub fn clear(&mut self) {
        self.slots.clear();
        if let Some(groups) = &mut self.groups {
            groups.clear();
        }
        self.views = 0;
    }

    /// Replaces a slot binding. Pass None to forget the slot.
    pub fn set(&mut self, slot: u32, range: Option<SlotRange<T>>) {
        let at = slot as usize;
        if range.is_none() && at >= self.slots.len() {
            return;
        }
        if at >= self.slots.len() {
            self.slots.resize_with(at + 1, || None);
        }
        let old = &mut self.slots[at];
        if let Some(groups) = &mut self.groups {
            if old
                .as_ref()
                .zip(range.as_ref())
                .is_some_and(|((a, lo, hi), (b, from, to))| {
                    std::sync::Arc::ptr_eq(a, b) && lo == from && hi == to
                })
            {
                return;
            }
            if let Some((copy, lo, hi)) = old.as_ref() {
                let key = std::sync::Arc::as_ptr(copy) as usize;
                let group = groups.get_mut(&key).expect("slot has a group");
                remove_endpoint(&mut group.starts, *lo);
                remove_endpoint(&mut group.ends, *hi);
                if let Some((&first, _)) = group.starts.first_key_value() {
                    group.range.1 = first;
                    group.range.2 = *group.ends.last_key_value().unwrap().0;
                } else {
                    groups.remove(&key);
                }
            }
            if let Some((copy, lo, hi)) = range.as_ref() {
                let key = std::sync::Arc::as_ptr(copy) as usize;
                let group = groups.entry(key).or_insert_with(|| SpanGroup {
                    range: (copy.clone(), *lo, *hi),
                    starts: Default::default(),
                    ends: Default::default(),
                });
                *group.starts.entry(*lo).or_default() += 1;
                *group.ends.entry(*hi).or_default() += 1;
                group.range.1 = group.range.1.min(*lo);
                group.range.2 = group.range.2.max(*hi);
            }
        }
        self.views = self.views + u32::from(range.is_some()) - u32::from(old.is_some());
        *old = range;
    }

    /// Slots absent from a periodic scan may have gone stale without a write.
    /// Leave the scanned slots in place so a mirror of the same range is a no-op.
    /// Scanned slots must belong to this partition and must be replayed with set.
    /// Panics if parts is zero, part is out of range, or a slot is in another partition.
    pub fn forget_missing(&mut self, part: u32, parts: u32, scanned: &[u32]) {
        assert!(part < parts);
        assert!(scanned.iter().all(|slot| slot % parts == part));
        if self.groups.is_none() {
            for slot in self
                .slots
                .iter_mut()
                .skip(part as usize)
                .step_by(parts as usize)
            {
                self.views -= u32::from(slot.take().is_some());
            }
            return;
        }
        let mut present = vec![false; self.slots.len().div_ceil(parts as usize)];
        for &slot in scanned {
            if let Some(present) = present.get_mut((slot / parts) as usize) {
                *present = true;
            }
        }
        for (offset, present) in present.into_iter().enumerate() {
            if !present {
                self.set(offset as u32 * parts + part, None);
            }
        }
    }

    /// Number of occupied slots.
    pub fn views(&self) -> u32 {
        self.views
    }

    /// Visits one bounding interval per resource, in unspecified order.
    pub fn visit_spans(&self, mut visit: impl FnMut(&SlotRange<T>)) {
        if let Some(groups) = &self.groups {
            groups.values().for_each(|group| visit(&group.range));
        } else {
            self.fold_spans().values().for_each(visit);
        }
    }
    fn fold_spans(&self) -> ByCopy<SlotRange<T>> {
        let mut spans = ByCopy::default();
        for (copy, from, to) in self.slots.iter().flatten() {
            let key = std::sync::Arc::as_ptr(copy) as usize;
            let span = spans
                .entry(key)
                .or_insert_with(|| (copy.clone(), *from, *to));
            span.1 = span.1.min(*from);
            span.2 = span.2.max(*to);
        }
        spans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slot_is_looked_at_again_in_a_round() {
        const SLOTS: u32 = 1000;
        let mut ranges = HeapRanges::new(true);
        let copy = std::sync::Arc::new(());
        ranges.set(7, None);
        assert_eq!(ranges.views, 0);
        for slot in (0..SLOTS).step_by(3) {
            ranges.set(slot, Some((copy.clone(), 0, 1)));
        }
        let parts = 16u32;
        for pass in 1..=u64::from(parts) {
            let part = (pass % u64::from(parts)) as u32;
            let scanned: Vec<_> = (0..SLOTS)
                .step_by(3)
                .filter(|slot| slot % parts == part)
                .collect();
            ranges.forget_missing(part, parts, &scanned);
            for slot in scanned {
                ranges.set(slot, Some((copy.clone(), pass, pass)));
            }
            assert_eq!(ranges.views, SLOTS.div_ceil(3));
            let folded = ranges.fold_spans();
            for (key, group) in ranges.groups.as_ref().unwrap() {
                assert_eq!(
                    (group.range.1, group.range.2),
                    (folded[key].1, folded[key].2)
                );
            }
        }
        assert!(
            ranges.slots.iter().flatten().all(|r| r.1 != 0),
            "a slot not looked at in a round"
        );
        ranges.forget_missing(3, parts, &[]);
        let folded = ranges.fold_spans();
        let group = ranges.groups.as_ref().unwrap().iter().next().unwrap();
        assert_eq!(
            (group.1.range.1, group.1.range.2),
            (folded[group.0].1, folded[group.0].2)
        );
        assert!(ranges.slots[3].is_none());
        ranges.clear();
        assert!(ranges.groups.as_ref().unwrap().is_empty());
    }

    #[test]
    #[ignore = "CPU benchmark of the heap span index"]
    fn km3x_heap_span_index_cost() {
        use std::sync::Arc;
        const SLOTS: u32 = 72_000;
        const PARTS: u32 = 16;
        let copies: Vec<_> = (0..4400u32).map(Arc::new).collect();
        let range = |slot: u32, shift: u64| {
            (
                copies[(slot * 7919 % 4400) as usize].clone(),
                u64::from(slot) + shift,
                u64::from(slot) + shift + 64,
            )
        };
        let mut legacy = HeapRanges::new(false);
        let mut indexed = HeapRanges::new(true);
        for slot in 0..SLOTS {
            legacy.set(slot, Some(range(slot, 0)));
            indexed.set(slot, Some(range(slot, 0)));
        }
        let mut samples = [Vec::new(), Vec::new()];
        for pass in 0..112 {
            let part = pass % PARTS;
            let scanned: Vec<_> = (part..SLOTS).step_by(PARTS as usize).collect();
            let updated: Vec<_> = (0..256)
                .map(|n| ((pass * 257 + n * 73) % SLOTS, u64::from(pass / PARTS) * 5))
                .collect();
            for (mode, ranges) in [(0, &mut legacy), (1, &mut indexed)] {
                let started = std::time::Instant::now();
                ranges.forget_missing(part, PARTS, &scanned);
                for &slot in &scanned {
                    ranges.set(slot, Some(range(slot, 0)));
                }
                for &(slot, shift) in &updated {
                    ranges.set(slot, Some(range(slot, shift)));
                }
                let mut bytes = 0;
                ranges.visit_spans(|(_, from, to)| bytes += to - from);
                std::hint::black_box(bytes);
                if pass >= 16 {
                    samples[mode].push(started.elapsed().as_secs_f64() * 1e3);
                }
            }
            let folded = legacy.fold_spans();
            let groups = indexed.groups.as_ref().unwrap();
            assert_eq!(folded.len(), groups.len());
            assert!(groups.iter().all(|(key, group)| {
                let span = &folded[key];
                (span.1, span.2) == (group.range.1, group.range.2)
            }));
        }
        for (mode, times) in samples.iter_mut().enumerate() {
            times.sort_unstable_by(f64::total_cmp);
            println!(
                "km3x_heap_span indexed={mode} samples={} p50_ms={:.4} p95_ms={:.4}",
                times.len(),
                times[times.len() / 2],
                times[times.len() * 95 / 100]
            );
        }
    }
}
