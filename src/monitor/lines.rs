//! The log as it arrives: bytes cut into lines, a line still coming shown
//! as far as it has come, and the code addresses a line names.

/// Where the C3's and the S3's code lives: ROM, IRAM and the flash the
/// firmware runs from (`0x4000_0000` up to `0x4400_0000`).
const CODE: std::ops::Range<u32> = 0x4000_0000..0x4400_0000;

/// The bytes received and not yet shown as a whole line.
#[derive(Default)]
pub struct Lines {
    pending: Vec<u8>,
    /// How much of `pending` is already on the screen (a line still coming).
    shown: usize,
}

/// What to put on the screen for some bytes: whole lines, and the start of
/// the next one.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// Each whole line, without its line ending, and how much of it was
    /// already shown.
    pub lines: Vec<(String, usize)>,
    /// The part of a line still coming not shown yet.
    pub partial: String,
}

impl Lines {
    /// Takes `bytes`; `quiet` says nothing more came for a while, so the
    /// start of a line still coming is shown too (a prompt has no newline).
    pub fn take(&mut self, bytes: &[u8], quiet: bool) -> Output {
        self.pending.extend_from_slice(bytes);
        let mut output = Output::default();
        while let Some(end) = self.pending.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = self.pending.drain(..=end).collect();
            let text = String::from_utf8_lossy(&line)
                .trim_end_matches(['\r', '\n'])
                .to_string();
            let shown = self.shown.min(text.len());
            self.shown = 0;
            output.lines.push((text, shown));
        }
        if quiet && self.pending.len() > self.shown {
            output.partial = String::from_utf8_lossy(&self.pending[self.shown..]).to_string();
            self.shown = self.pending.len();
        }
        output
    }
}

/// The code addresses in `line`: each `0x` and eight hex digits in
/// [`CODE`], once, in order.
pub fn code_addresses(line: &str) -> Vec<u32> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("0x") {
        let digits: String = rest[start + 2..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .collect();
        rest = &rest[start + 2 + digits.len()..];
        if digits.len() != 8 {
            continue;
        }
        if let Ok(address) = u32::from_str_radix(&digits, 16)
            && CODE.contains(&address)
            && !found.contains(&address)
        {
            found.push(address);
        }
    }
    found
}

/// Whether `line` says a dessen app panicked (the firmware's own words).
pub fn is_app_panic(line: &str) -> bool {
    line.contains("App panicked")
}
