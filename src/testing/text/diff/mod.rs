//! difflib's unified diff, over the lines `Matcher` matches.

use crate::testing::text::diff::matcher::Matcher;

mod matcher;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tag {
    Equal,
    Replace,
    Delete,
    Insert,
}

/// One of difflib's opcodes: lines `old_start..old_end` of the old text
/// become lines `new_start..new_end` of the new.
#[derive(Clone, Copy, Debug)]
pub(super) struct Opcode {
    pub(super) tag: Tag,
    pub(super) old_start: usize,
    pub(super) old_end: usize,
    pub(super) new_start: usize,
    pub(super) new_end: usize,
}

/// difflib's `_format_range_unified`.
pub(super) fn range(start: usize, stop: usize) -> String {
    let mut beginning = start + 1;
    let length = stop - start;
    if length == 1 {
        return beginning.to_string();
    }
    if length == 0 {
        beginning -= 1;
    }
    format!("{beginning},{length}")
}

/// difflib's `get_grouped_opcodes(0)`: the changes, each group ended by any
/// unchanged run.
pub(super) fn grouped_opcodes(mut codes: Vec<Opcode>) -> Vec<Vec<Opcode>> {
    if codes.is_empty() {
        codes.push(Opcode {
            tag: Tag::Equal,
            old_start: 0,
            old_end: 1,
            new_start: 0,
            new_end: 1,
        });
    }
    if let Some(first) = codes.first_mut().filter(|code| code.tag == Tag::Equal) {
        first.old_start = first.old_end;
        first.new_start = first.new_end;
    }
    if let Some(last) = codes.last_mut().filter(|code| code.tag == Tag::Equal) {
        last.old_end = last.old_start;
        last.new_end = last.new_start;
    }
    let mut groups: Vec<Vec<Opcode>> = Vec::new();
    let mut group: Vec<Opcode> = Vec::new();
    for mut code in codes {
        if code.tag == Tag::Equal && code.old_end > code.old_start {
            // n = 0: any unchanged run ends a group
            group.push(Opcode {
                tag: Tag::Equal,
                old_start: code.old_start,
                old_end: code.old_start,
                new_start: code.new_start,
                new_end: code.new_start,
            });
            groups.push(std::mem::take(&mut group));
            code.old_start = code.old_end;
            code.new_start = code.new_end;
        }
        group.push(code);
    }
    if !group.is_empty() && (group.len() != 1 || group[0].tag != Tag::Equal) {
        groups.push(group);
    }
    groups
}

/// `difflib.unified_diff(a, b, from, to, lineterm="", n=0)`.
pub fn unified_diff(before: &[String], after: &[String], from: &str, to: &str) -> Vec<String> {
    let groups = grouped_opcodes(Matcher::new(before, after).opcodes());
    let mut out = Vec::new();
    for hunk in &groups {
        if out.is_empty() {
            out.push(format!("--- {from}"));
            out.push(format!("+++ {to}"));
        }
        let (first, last) = (hunk[0], hunk[hunk.len() - 1]);
        out.push(format!(
            "@@ -{} +{} @@",
            range(first.old_start, last.old_end),
            range(first.new_start, last.new_end)
        ));
        for code in hunk {
            if code.tag == Tag::Equal {
                out.extend(
                    before[code.old_start..code.old_end]
                        .iter()
                        .map(|line| format!(" {line}")),
                );
                continue;
            }
            if matches!(code.tag, Tag::Replace | Tag::Delete) {
                out.extend(
                    before[code.old_start..code.old_end]
                        .iter()
                        .map(|line| format!("-{line}")),
                );
            }
            if matches!(code.tag, Tag::Replace | Tag::Insert) {
                out.extend(
                    after[code.new_start..code.new_end]
                        .iter()
                        .map(|line| format!("+{line}")),
                );
            }
        }
    }
    out
}
