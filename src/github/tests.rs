use std::io::Write;
use std::net::{Ipv4Addr, TcpListener};
use std::thread;

use crate::emulator::web::server::request::read_head;
use crate::github::{Client, limit_reached};

/// A server that answers every request with `head` (status line and
/// headers) and an empty body.
fn answering(head: &'static str) -> String {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("binds");
    let url = format!(
        "http://127.0.0.1:{}",
        listener.local_addr().expect("a port").port()
    );
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let _ = read_head(&mut stream);
            let answer = format!("{head}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    url
}

#[test]
fn says_when_the_hourly_limit_is_used_up() {
    let without =
        limit_reached(Some("0"), Some("1000"), 1000 - 12 * 60 + 5, false).expect("used up");
    assert!(without.contains("without a token"), "{without}");
    assert!(without.contains("resets in 12 minutes"), "{without}");
    assert!(without.contains("GH_TOKEN"), "{without}");
    let with = limit_reached(Some("0"), Some("1000"), 990, true).expect("used up");
    assert!(with.contains("for this token"), "{with}");
    assert!(with.contains("resets in a minute"), "{with}");
    assert!(!with.contains("GH_TOKEN"), "{with}");
    assert!(
        limit_reached(Some("0"), None, 0, false)
            .expect("used up")
            .contains("within the hour")
    );
    assert_eq!(limit_reached(Some("3"), Some("1000"), 0, false), None);
    assert_eq!(limit_reached(None, None, 0, false), None, "another refusal");
}

#[test]
fn a_used_up_limit_is_an_error_another_refusal_a_status() {
    let limited = answering("HTTP/1.1 403 Forbidden\r\nX-RateLimit-Remaining: 0");
    let problem = Client::new(&limited, None)
        .get(&format!("{limited}/repos"), "application/json")
        .expect_err("the limit is used up");
    assert!(problem.to_string().contains("hourly limit"), "{problem}");
    let limited = answering("HTTP/1.1 429 Too Many Requests\r\nX-RateLimit-Remaining: 0");
    assert!(
        Client::new(&limited, None)
            .get(&format!("{limited}/repos"), "application/json")
            .is_err()
    );

    let forbidden = answering("HTTP/1.1 403 Forbidden\r\nX-RateLimit-Remaining: 59");
    let (status, _) = Client::new(&forbidden, None)
        .get(&format!("{forbidden}/repos"), "application/json")
        .expect("an answer");
    assert_eq!(status, 403);
}
