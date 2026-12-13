use crate::emulator::Board;
use crate::emulator::web::server::link::{PageLink, percent_encode};

#[test]
fn encodes_a_url_as_one_query_value() {
    assert_eq!(
        percent_encode("http://127.0.0.1:52011/card.img?v=1&x=a b"),
        "http%3A%2F%2F127.0.0.1%3A52011%2Fcard.img%3Fv%3D1%26x%3Da%20b"
    );
}

#[test]
fn keeps_unreserved_characters() {
    assert_eq!(percent_encode("Az09-._~"), "Az09-._~");
}

#[test]
fn encodes_every_byte_of_a_multibyte_character() {
    assert_eq!(percent_encode("ã"), "%C3%A3");
}

#[test]
fn builds_the_page_link() {
    let link = PageLink {
        origin: "http://127.0.0.1:8417",
        flash: "/firmware.bin",
        sd: "/card.img",
        board: Board::X3,
        turbo: None,
        wifi: None,
        ghosting: None,
    };
    assert_eq!(
        link.to_string(),
        "http://127.0.0.1:8417/?flash=%2Ffirmware.bin&sd=%2Fcard.img&device=x3"
    );
}

#[test]
fn adds_the_settings_it_is_given() {
    let link = PageLink {
        origin: "http://127.0.0.1:1",
        flash: "f",
        sd: "s",
        board: Board::X4Pro,
        turbo: Some(true),
        wifi: Some(false),
        ghosting: Some(false),
    };
    assert!(
        link.to_string()
            .ends_with("?flash=f&sd=s&device=x4pro&turbo=1&wifi=0&ghosting=0")
    );
}

#[test]
fn every_board_has_the_pages_device_name() {
    let names = [Board::X3, Board::X4, Board::X4Pro, Board::Picco].map(Board::name);
    assert_eq!(names, ["x3", "x4", "x4pro", "picco"]);
}
