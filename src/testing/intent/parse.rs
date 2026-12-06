//! Reading a check as a scenario file writes it.

use crate::testing::intent::relations::RELATIONS;
use crate::testing::intent::{Ask, IntentCheck, Subject};

// ---- reading a check ----------------------------------------------------------

pub(super) struct Token {
    pub(super) text: String,
    pub(super) quoted: bool,
}

pub(super) fn tokenize(line: &str) -> Option<Vec<Token>> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut position = 0;
    let close = |from: usize| {
        chars[from..]
            .iter()
            .position(|&character| character == '"')
            .map(|offset| offset + from)
    };
    while position < chars.len() {
        if chars[position].is_ascii_whitespace() {
            position += 1;
            continue;
        }
        let mut token = Token {
            text: String::new(),
            quoted: false,
        };
        if chars[position] == '"' {
            let end = close(position + 1)?;
            token.text = chars[position + 1..end].iter().collect();
            token.quoted = true;
            position = end + 1;
        } else {
            // a word; a quoted part inside it (key="two words") joins it
            while position < chars.len() && !chars[position].is_ascii_whitespace() {
                if chars[position] == '"' {
                    let end = close(position + 1)?;
                    token.text.extend(&chars[position + 1..end]);
                    position = end + 1;
                } else {
                    token.text.push(chars[position]);
                    position += 1;
                }
            }
        }
        out.push(token);
    }
    Some(out)
}

pub(super) fn is_word(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
}

pub(super) fn is_predicate_start(token: &Token) -> bool {
    !token.quoted
        && (token.text == "is"
            || RELATIONS
                .iter()
                .any(|relation| relation.words.split(' ').next() == Some(token.text.as_str())))
}

/// `[kind] ["label"] [#n]`, stopping before a predicate.
pub(super) fn read_subject(
    tokens: &[Token],
    position: &mut usize,
    stop_at_predicate: bool,
) -> Result<Subject, String> {
    let mut subject = Subject::default();
    if let Some(token) = tokens.get(*position)
        && !token.quoted
        && is_word(&token.text)
        && !(stop_at_predicate && is_predicate_start(token))
    {
        subject.kind.clone_from(&token.text);
        *position += 1;
    }
    if let Some(token) = tokens.get(*position).filter(|token| token.quoted) {
        subject.label = Some(token.text.clone());
        *position += 1;
    }
    if let Some(token) = tokens
        .get(*position)
        .filter(|token| !token.quoted && token.text.len() > 1 && token.text.starts_with('#'))
    {
        subject.rank = atoi(&token.text[1..]);
        if subject.rank == 0 {
            return Err(format!(
                "#{} is not a place among several (#1, #2, ...)",
                &token.text[1..]
            ));
        }
        *position += 1;
    }
    if subject.kind.is_empty() && subject.label.is_none() {
        return Err("name a thing: a \"label\", a kind, or both".into());
    }
    Ok(subject)
}

/// C's `atoi`, for a place: its leading digits, 0 for none or a negative.
pub(super) fn atoi(text: &str) -> usize {
    let text = text.trim_start();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let number: usize = digits
        .bytes()
        .take_while(u8::is_ascii_digit)
        .fold(0, |number, digit| {
            number
                .saturating_mul(10)
                .saturating_add(usize::from(digit - b'0'))
        });
    if negative { 0 } else { number }
}

/// After `is`: `shown`, `missing`, or `key=value ...`.
pub(super) fn read_is(check: &mut IntentCheck, tokens: &[Token]) -> Result<(), String> {
    if tokens.len() == 1
        && !tokens[0].quoted
        && (tokens[0].text == "shown" || tokens[0].text == "missing")
    {
        check.ask = Ask::Shown;
        if tokens[0].text == "missing" {
            check.negated = !check.negated;
        }
        return Ok(());
    }
    if tokens.is_empty() {
        return Err("is what? shown, missing, or key=value".into());
    }
    let mut props = Vec::new();
    for token in tokens {
        match token.text.split_once('=') {
            Some((key, value)) if !token.quoted && is_word(key) => {
                props.push((key.to_string(), value.to_string()));
            }
            _ => {
                return Err(format!(
                    "is takes key=value (or shown, missing), not {}",
                    token.text
                ));
            }
        }
    }
    check.ask = Ask::Props(props);
    Ok(())
}

/// Reads `check ...` (without the word check).
pub fn parse_check(text: &str) -> Result<IntentCheck, String> {
    let mut check = IntentCheck {
        ..IntentCheck::default()
    };
    let tokens = tokenize(text).ok_or("unbalanced quotes")?;
    let mut position = 0;
    if tokens
        .first()
        .is_some_and(|token| !token.quoted && token.text == "not")
    {
        check.negated = true;
        position += 1;
    }
    check.subject = read_subject(&tokens, &mut position, true)?;
    let Some(next) = tokens.get(position) else {
        return Err("say what to check: is ..., or where it is (below \"...\")".into());
    };
    if !next.quoted && next.text == "is" {
        read_is(&mut check, &tokens[position + 1..])?;
        return Ok(check);
    }
    for (index, relation) in RELATIONS.iter().enumerate() {
        let words: Vec<&str> = relation.words.split(' ').collect();
        if position + words.len() > tokens.len() {
            continue;
        }
        if !words
            .iter()
            .zip(&tokens[position..])
            .all(|(word, token)| !token.quoted && token.text == *word)
        {
            continue;
        }
        position += words.len();
        let object = read_subject(&tokens, &mut position, false)?;
        if let Some(extra) = tokens.get(position) {
            return Err(format!("unexpected {} after the check", extra.text));
        }
        check.ask = Ask::Where(index, object);
        return Ok(check);
    }
    let known: Vec<&str> = RELATIONS.iter().map(|relation| relation.words).collect();
    Err(format!(
        "unknown relation {} (known: is, {})",
        tokens[position].text,
        known.join(", ")
    ))
}
