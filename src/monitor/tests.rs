use crate::monitor::lines::{Lines, code_addresses, is_app_panic};

#[test]
fn cuts_the_log_into_lines() {
    let mut lines = Lines::default();
    let output = lines.take(b"boot\r\n[INF] ready\r\nhal", false);
    assert_eq!(
        output.lines,
        [("boot".to_string(), 0), ("[INF] ready".to_string(), 0)]
    );
    assert_eq!(output.partial, "");
    // Nothing more for a while: the start of the line still coming shows.
    let output = lines.take(b"", true);
    assert_eq!((output.lines.len(), output.partial.as_str()), (0, "hal"));
    // Its end shows only what was not shown yet.
    let output = lines.take(b"f done\n", false);
    assert_eq!(output.lines, [("half done".to_string(), 3)]);
    assert_eq!(lines.take(b"", true).partial, "");
}

#[test]
fn finds_the_code_addresses_a_line_names() {
    let backtrace = "Backtrace: 0x42012abc:0x3fcebd40 0x40378f10:0x3fcebd60 0x42012abc:0x3fcebd80";
    assert_eq!(code_addresses(backtrace), [0x4201_2abc, 0x4037_8f10]);
    assert_eq!(
        code_addresses("MEPC    : 0x4200a1b2  RA      : 0x4200c3d4  SP : 0x3fc9e000"),
        [0x4200_a1b2, 0x4200_c3d4]
    );
    assert_eq!(
        code_addresses("heap 0x3fc80000, id 0x42, 0x4200a1b2c"),
        Vec::<u32>::new()
    );
}

#[test]
fn knows_a_dessen_apps_panic() {
    assert!(is_app_panic(
        "[ERR] [DSN] App panicked: out of memory (/plugins/opds/app.bin)"
    ));
    assert!(!is_app_panic("[INF] [DSN] App started"));
}
