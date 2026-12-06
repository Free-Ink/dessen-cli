use crate::emulator::card::home_app::with_home_app;

#[test]
fn makes_settings_for_a_blank_card() {
    let settings = with_home_app(None, "/plugins/hello/app.bin").expect("merges");
    assert_eq!(
        String::from_utf8(settings).expect("UTF-8"),
        r#"{"customHomeApp":"/plugins/hello/app.bin","pluginsEnabled":1}"#
    );
}

#[test]
fn keeps_the_other_settings_in_their_order() {
    let existing = br#"{"sleepScreen":0,"pluginsEnabled":0,"customHomeApp":"","fontSize":14}"#;
    let settings = with_home_app(Some(existing), "/plugins/hello/app.bin").expect("merges");
    assert_eq!(
        String::from_utf8(settings).expect("UTF-8"),
        r#"{"sleepScreen":0,"pluginsEnabled":1,"customHomeApp":"/plugins/hello/app.bin","fontSize":14}"#
    );
}

#[test]
fn refuses_settings_that_are_not_an_object() {
    assert!(with_home_app(Some(b"[1]"), "/plugins/hello/app.bin").is_err());
    assert!(with_home_app(Some(b"{"), "/plugins/hello/app.bin").is_err());
}
