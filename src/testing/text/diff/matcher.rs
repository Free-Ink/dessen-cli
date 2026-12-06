//! difflib's `SequenceMatcher`, ported: the longest matching blocks of two
//! lists of lines, and the edits between them.

use std::collections::BTreeMap;

use crate::testing::text::diff::{Opcode, Tag};

/// `difflib.SequenceMatcher(None, a, b)`, autojunk on, for `get_opcodes()`.
pub(super) struct Matcher<'lines> {
    pub(super) old: &'lines [String],
    pub(super) new: &'lines [String],
    /// Where each line of the new text is (difflib's `b2j`).
    pub(super) new_positions: BTreeMap<&'lines str, Vec<usize>>,
}

impl<'lines> Matcher<'lines> {
    pub(super) fn new(old: &'lines [String], new: &'lines [String]) -> Self {
        let mut new_positions: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (position, line) in new.iter().enumerate() {
            new_positions
                .entry(line.as_str())
                .or_default()
                .push(position);
        }
        if new.len() >= 200 {
            // autojunk: drop the popular lines
            let popular = new.len() / 100 + 1;
            new_positions.retain(|_, positions| positions.len() <= popular);
        }
        Matcher {
            old,
            new,
            new_positions,
        }
    }

    /// difflib's `find_longest_match`: where in each text the longest run of
    /// equal lines starts, and its length.
    pub(super) fn longest(
        &self,
        old_low: usize,
        old_high: usize,
        new_low: usize,
        new_high: usize,
    ) -> (usize, usize, usize) {
        let (mut best_old, mut best_new, mut best_size) = (old_low, new_low, 0);
        // The length of the run of equal lines ending at each new line.
        let mut run_lengths: BTreeMap<usize, usize> = BTreeMap::new();
        for old_index in old_low..old_high {
            let mut next_lengths = BTreeMap::new();
            if let Some(positions) = self.new_positions.get(self.old[old_index].as_str()) {
                for &new_index in positions {
                    if new_index < new_low {
                        continue;
                    }
                    if new_index >= new_high {
                        break;
                    }
                    let before = if new_index > 0 {
                        run_lengths.get(&(new_index - 1)).copied().unwrap_or(0)
                    } else {
                        0
                    };
                    let length = before + 1;
                    next_lengths.insert(new_index, length);
                    if length > best_size {
                        best_old = old_index + 1 - length;
                        best_new = new_index + 1 - length;
                        best_size = length;
                    }
                }
            }
            run_lengths = next_lengths;
        }
        while best_old > old_low
            && best_new > new_low
            && self.old[best_old - 1] == self.new[best_new - 1]
        {
            best_old -= 1;
            best_new -= 1;
            best_size += 1;
        }
        while best_old + best_size < old_high
            && best_new + best_size < new_high
            && self.old[best_old + best_size] == self.new[best_new + best_size]
        {
            best_size += 1;
        }
        (best_old, best_new, best_size)
    }

    /// difflib's `get_matching_blocks`: the runs of equal lines, in order,
    /// adjacent ones joined, ending with an empty one at the ends.
    pub(super) fn matching_blocks(&self) -> Vec<(usize, usize, usize)> {
        let mut blocks: Vec<(usize, usize, usize)> = Vec::new();
        let mut queue = vec![(0, self.old.len(), 0, self.new.len())];
        while let Some((old_low, old_high, new_low, new_high)) = queue.pop() {
            let (old_start, new_start, size) = self.longest(old_low, old_high, new_low, new_high);
            if size > 0 {
                blocks.push((old_start, new_start, size));
                if old_low < old_start && new_low < new_start {
                    queue.push((old_low, old_start, new_low, new_start));
                }
                if old_start + size < old_high && new_start + size < new_high {
                    queue.push((old_start + size, old_high, new_start + size, new_high));
                }
            }
        }
        blocks.sort_unstable();
        let mut merged = Vec::new();
        let mut current = (0, 0, 0);
        for block in blocks {
            if current.0 + current.2 == block.0 && current.1 + current.2 == block.1 {
                current.2 += block.2;
            } else {
                if current.2 > 0 {
                    merged.push(current);
                }
                current = block;
            }
        }
        if current.2 > 0 {
            merged.push(current);
        }
        merged.push((self.old.len(), self.new.len(), 0));
        merged
    }

    pub(super) fn opcodes(&self) -> Vec<Opcode> {
        let mut out = Vec::new();
        let (mut old_at, mut new_at) = (0, 0);
        for (block_old, block_new, block_size) in self.matching_blocks() {
            let tag = if old_at < block_old && new_at < block_new {
                Some(Tag::Replace)
            } else if old_at < block_old {
                Some(Tag::Delete)
            } else if new_at < block_new {
                Some(Tag::Insert)
            } else {
                None
            };
            if let Some(tag) = tag {
                out.push(Opcode {
                    tag,
                    old_start: old_at,
                    old_end: block_old,
                    new_start: new_at,
                    new_end: block_new,
                });
            }
            old_at = block_old + block_size;
            new_at = block_new + block_size;
            if block_size > 0 {
                out.push(Opcode {
                    tag: Tag::Equal,
                    old_start: block_old,
                    old_end: old_at,
                    new_start: block_new,
                    new_end: new_at,
                });
            }
        }
        out
    }
}
