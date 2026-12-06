use crate::settings::Settings;

#[test]
fn sets_and_unsets_keys() {
    let here = std::env::current_dir().unwrap();
    let mut settings = Settings::default();
    settings.set("emulator", ".").unwrap();
    settings.set("firmware.X4Pro", ".").unwrap();
    settings.set("run.board", "x4pro").unwrap();
    assert_eq!(settings.emulator.as_deref(), Some(here.join(".").as_path()));
    assert_eq!(
        settings
            .entries()
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>(),
        ["emulator", "firmware.x4pro", "run.board"]
    );
    settings.unset("firmware.x4pro").unwrap();
    assert!(settings.firmware.is_empty());
    assert!(settings.unset("firmware.x4pro").is_err());
}

#[test]
fn refuses_what_it_does_not_know() {
    let mut settings = Settings::default();
    let unknown = settings.set("colour", "blue").unwrap_err();
    assert!(unknown.to_string().starts_with("dsn has no setting colour"));
    let board = settings.set("run.board", "kindle").unwrap_err();
    assert!(board.to_string().starts_with("kindle is not a board"));
    let missing = settings.set("emulator", "/no/such/dessen").unwrap_err();
    assert_eq!(missing.to_string(), "/no/such/dessen does not exist");
}

#[test]
fn reads_back_what_it_writes() {
    let mut settings = Settings::default();
    settings.set("emulator", ".").unwrap();
    settings.set("run.board", "x3").unwrap();
    let text = toml::to_string(&settings).unwrap();
    assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
    assert!(toml::from_str::<Settings>("colour = 1").is_err());
}
