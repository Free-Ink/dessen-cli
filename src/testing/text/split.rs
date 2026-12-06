//! Python's `str.splitlines()` and `shlex.split()`.

/// `str.splitlines()`: at `\n`, `\r` and `\r\n`, without the breaks.
pub fn split_lines(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut position = 0;
    while position < bytes.len() {
        if bytes[position] == b'\n' || bytes[position] == b'\r' {
            out.push(text[start..position].to_string());
            if bytes[position] == b'\r'
                && position + 1 < bytes.len()
                && bytes[position + 1] == b'\n'
            {
                position += 1;
            }
            start = position + 1;
        }
        position += 1;
    }
    if start < bytes.len() {
        out.push(text[start..].to_string());
    }
    out
}

/// `shlex.split(text)`: words split at blanks, `'...'` taken as is, `"..."`
/// with `\` escaping `\ " $ \`` and a newline, and `\` escaping any character
/// outside quotes. `None` for unbalanced quotes or a trailing `\`.
pub fn shell_split(text: &str) -> Option<Vec<String>> {
    let chars: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut position = 0;
    while position < chars.len() {
        let character = chars[position];
        match character {
            ' ' | '\t' | '\n' | '\r' => {
                if in_word {
                    words.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            '\'' => {
                let end = chars[position + 1..]
                    .iter()
                    .position(|&quoted| quoted == '\'')?
                    + position
                    + 1;
                word.extend(&chars[position + 1..end]);
                position = end;
                in_word = true;
            }
            '"' => {
                position += 1;
                loop {
                    let quoted = *chars.get(position)?;
                    if quoted == '"' {
                        break;
                    }
                    if quoted == '\\'
                        && chars
                            .get(position + 1)
                            .is_some_and(|next| "\\\"$`\n".contains(*next))
                    {
                        position += 1;
                    }
                    word.push(chars[position]);
                    position += 1;
                }
                in_word = true;
            }
            '\\' => {
                position += 1;
                word.push(*chars.get(position)?);
                in_word = true;
            }
            _ => {
                word.push(character);
                in_word = true;
            }
        }
        position += 1;
    }
    if in_word {
        words.push(word);
    }
    Some(words)
}
