//! One draw call of the trace, read into an [`Op`].

use crate::testing::trace::cursor::Cursor;
use crate::testing::trace::{Op, Rect};

/// `(?: r(\d+)/(\d+))?$`
pub(super) fn rounded(cursor: &mut Cursor, op: &mut Op) -> Option<()> {
    if cursor.literal(" r") {
        op.radius = cursor.unsigned()?;
        cursor.literal("/").then_some(())?;
        cursor.unsigned()?;
    }
    cursor.end().then_some(())
}

pub(super) fn need(ok: bool) -> Option<()> {
    ok.then_some(())
}

pub(super) fn parse_fill(cursor: &mut Cursor, op: &mut Op) -> Option<()> {
    need(cursor.literal("fill "))?;
    op.rect = cursor.rect()?;
    need(cursor.literal(" c"))?;
    op.color = cursor.digit()?;
    op.dithered = cursor.literal(" d");
    rounded(cursor, op)
}

pub(super) fn parse_stroke(cursor: &mut Cursor, op: &mut Op) -> Option<()> {
    need(cursor.literal("stroke "))?;
    op.rect = cursor.rect()?;
    need(cursor.literal(" w"))?;
    op.width = cursor.unsigned()?;
    need(cursor.literal(" c"))?;
    op.color = cursor.digit()?;
    rounded(cursor, op)
}

pub(super) fn parse_line(cursor: &mut Cursor, op: &mut Op) -> Option<()> {
    need(cursor.literal("line "))?;
    let (start_x, start_y) = cursor.point()?;
    need(cursor.literal(" - "))?;
    let (end_x, end_y) = cursor.point()?;
    need(cursor.literal(" w"))?;
    op.width = cursor.unsigned()?;
    need(cursor.literal(" c"))?;
    op.color = cursor.digit()?;
    op.dithered = cursor.literal(" d");
    let pad = op.width / 2;
    op.rect = Rect::new(
        start_x.min(end_x) - pad,
        start_y.min(end_y) - pad,
        (end_x - start_x).abs() + 1 + 2 * pad,
        (end_y - start_y).abs() + 1 + 2 * pad,
    );
    need(cursor.end())
}

pub(super) fn parse_triangle(cursor: &mut Cursor, op: &mut Op) -> Option<()> {
    need(cursor.literal("triangle "))?;
    let first = cursor.point()?;
    need(cursor.literal(" "))?;
    let second = cursor.point()?;
    need(cursor.literal(" "))?;
    let third = cursor.point()?;
    need(cursor.literal(" c"))?;
    op.color = cursor.digit()?;
    op.dithered = cursor.literal(" d");
    let (columns, rows) = ([first.0, second.0, third.0], [first.1, second.1, third.1]);
    let (left, top) = (*columns.iter().min()?, *rows.iter().min()?);
    op.rect = Rect::new(
        left,
        top,
        columns.iter().max()? - left + 1,
        rows.iter().max()? - top + 1,
    );
    need(cursor.end())
}

pub(super) fn parse_text(cursor: &mut Cursor, op: &mut Op) -> Option<()> {
    need(cursor.literal("text "))?;
    op.rect = cursor.rect()?;
    need(cursor.literal(" f"))?;
    op.font = cursor.unsigned()?;
    need(cursor.literal(" "))?;
    op.align = cursor.word()?;
    need(cursor.literal(" c"))?;
    op.color = cursor.digit()?;
    need(cursor.literal(" m"))?;
    cursor.unsigned()?;
    loop {
        if cursor.literal(" | ") {
            break;
        }
        if cursor.literal(" ink ") {
            op.ink = cursor.rect()?;
            need(cursor.literal(" | "))?;
            op.has_ink = true;
            break;
        }
        need(cursor.literal(" "))?;
        if cursor.word()?.contains("rot") {
            op.rotated = true;
        }
    }
    op.text = cursor.rest();
    Some(())
}

pub(super) fn parse_bitmap(cursor: &mut Cursor, op: &mut Op) -> Option<()> {
    need(cursor.literal("bitmap "))?;
    op.rect = cursor.rect()?;
    need(cursor.literal(" src "))?;
    cursor.unsigned()?;
    need(cursor.literal("x"))?;
    cursor.unsigned()?;
    need(cursor.literal(" m"))?;
    cursor.unsigned()?;
    need(cursor.literal(" c"))?;
    op.color = cursor.digit()?;
    op.dithered = cursor.literal(" d");
    if cursor.literal(" rot") {
        cursor.digit()?;
    }
    need(cursor.end())
}

pub(super) fn parse_clip(cursor: &mut Cursor, op: &mut Op) -> Option<()> {
    need(cursor.literal("clip "))?;
    op.rect = cursor.rect()?;
    need(cursor.end())
}

pub(super) fn parse_op_into(line: &str, op: &mut Op) -> Option<()> {
    let cursor = &mut Cursor {
        bytes: line.as_bytes(),
        position: 0,
    };
    match op.kind.as_str() {
        "fill" => parse_fill(cursor, op),
        "stroke" => parse_stroke(cursor, op),
        "line" => parse_line(cursor, op),
        "triangle" => parse_triangle(cursor, op),
        "text" => parse_text(cursor, op),
        "bitmap" => parse_bitmap(cursor, op),
        "clip" => parse_clip(cursor, op),
        _ => None,
    }
}

/// One draw call from its trace line; `None` for a line that is no draw call
/// the trace knows.
pub fn parse_op(line: &str) -> Option<Op> {
    let mut op = Op {
        line: line.to_string(),
        kind: line.split(' ').next().unwrap_or("").to_string(),
        ..Op::default()
    };
    parse_op_into(line, &mut op)?;
    Some(op)
}
