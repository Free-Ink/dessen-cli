use std::collections::HashMap;
use std::process::Command;

use crate::changelog::history::{Commit, commits, date_of, tag_at, tag_before};
use crate::changelog::{
    Change, Person, Release, UNRELEASED, changes, insert, section, thanked, with_logins,
};

fn person(name: &str) -> Person {
    Person {
        name: name.into(),
        email: format!("{}@example.org", name.to_lowercase()),
        login: None,
    }
}

fn commit(subject: &str, body: &str, author: &str) -> Commit {
    Commit {
        sha: format!("sha-{subject}"),
        subject: subject.into(),
        body: body.into(),
        author: person(author),
        merged: Vec::new(),
    }
}

/// Everyone the changes thank, once each.
fn everyone(changes: &[Change]) -> Vec<String> {
    let people: Vec<Person> = changes
        .iter()
        .flat_map(|change| change.people.clone())
        .collect();
    thanked(&people)
}

fn texts(changes: &[Change]) -> Vec<&str> {
    changes.iter().map(|change| change.text.as_str()).collect()
}

fn found_merge() -> Commit {
    Commit {
        merged: vec![commit("Search", "", "Bo")],
        ..commit("Merge pull request #14 from bo/search", "", "Ana")
    }
}

#[test]
fn a_pull_request_is_one_change_by_the_people_who_wrote_it() {
    let merge = Commit {
        merged: vec![
            commit("Search the catalogue", "", "Bo"),
            commit(
                "Show results",
                "Co-authored-by: Cy Diaz <cy@example.org>",
                "Bo",
            ),
        ],
        ..commit(
            "Merge pull request #14 from bo/search",
            "Search an OPDS catalogue",
            "Ana",
        )
    };
    let found = changes(&[commit("Fix the title (#13)", "", "Ana"), merge]);
    assert_eq!(
        texts(&found),
        ["Fix the title (#13)", "Search an OPDS catalogue (#14)"]
    );
    let numbered = Commit {
        body: "Search a catalogue (#14)".into(),
        ..found_merge()
    };
    assert_eq!(
        texts(&changes(&[numbered])),
        ["Search a catalogue (#14)"],
        "a title with its number keeps one"
    );
    assert_eq!(
        everyone(&found),
        ["Ana", "Bo", "Cy Diaz"],
        "the merged commits' authors, not who pressed merge"
    );
}

#[test]
fn a_merge_that_says_nothing_lists_what_it_brought_in() {
    let merge = Commit {
        merged: vec![commit("One", "", "Bo"), commit("Two", "", "Bo")],
        ..commit("Merge branch 'feature'", "", "Ana")
    };
    assert_eq!(
        texts(&changes(std::slice::from_ref(&merge))),
        ["One", "Two"]
    );
    let untitled = Commit {
        subject: "Merge pull request #13 from bo/feature".into(),
        ..merge
    };
    assert_eq!(texts(&changes(&[untitled])), ["One (#13)", "Two (#13)"]);
}

#[test]
fn thanks_each_person_once_and_no_bots() {
    let found = changes(&[
        commit("One", "", "Ana"),
        commit("Two", "Co-Authored-By: Ana <ana@example.org>", "Bo"),
        commit("Three", "", "dependabot[bot]"),
        commit("Four", "co-authored-by: Dee <dee@example.org>", "Ana"),
    ]);
    assert_eq!(everyone(&found), ["Ana", "Bo", "Dee"]);
}

#[test]
fn writes_a_release() {
    let release = Release {
        title: "v0.2.0".into(),
        date: Some("2026-12-06".into()),
        changes: changes(&[
            commit("One", "", "Ana"),
            commit("Two", "", "Bo"),
            commit("Three", "", "Cy"),
        ]),
    };
    assert_eq!(
        release.markdown(),
        "## v0.2.0 (2026-12-06)\n\n- One (Thanks Ana)\n- Two (Thanks Bo)\n- Three (Thanks Cy)\n"
    );
    let nothing = Release {
        title: UNRELEASED.into(),
        date: None,
        changes: Vec::new(),
    };
    assert_eq!(nothing.markdown(), "## Unreleased\n\nNo changes.\n");
}

fn release(title: &str, change: &str) -> Release {
    Release {
        title: title.into(),
        date: None,
        changes: changes(&[commit(change, "", "Ana")]),
    }
}

#[test]
fn puts_the_section_above_the_last_release_or_in_place_of_its_own() {
    let first = insert("", &release("v0.1.0", "One"));
    assert_eq!(first, "# Changelog\n\n## v0.1.0\n\n- One (Thanks Ana)\n");
    let unreleased = insert(&first, &release(UNRELEASED, "Two"));
    assert!(unreleased.starts_with("# Changelog\n\n## Unreleased\n\n- Two (Thanks Ana)\n"));
    assert!(unreleased.ends_with("\n## v0.1.0\n\n- One (Thanks Ana)\n"));
    let released = insert(&unreleased, &release("v0.2.0", "Two"));
    assert_eq!(
        released,
        "# Changelog\n\n## v0.2.0\n\n- Two (Thanks Ana)\n\n## v0.1.0\n\n- One (Thanks Ana)\n",
        "the release takes the Unreleased section's place"
    );
    assert_eq!(insert(&released, &release("v0.2.0", "Two")), released);
}

/// A repository with a release, a pull request merged after it, and a tag.
fn repository(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("dsn-changelog-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let git = |arguments: &[&str], author: &str| {
        let status = Command::new("git")
            .arg("-C")
            .arg(&folder)
            .args(["-c", &format!("user.name={author}")])
            .args([
                "-c",
                &format!("user.email={}@example.org", author.to_lowercase()),
            ])
            .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
            .args(arguments)
            .env("GIT_COMMITTER_DATE", "2026-12-06T12:00:00Z")
            .status()
            .expect("git runs");
        assert!(status.success(), "git {arguments:?}");
    };
    git(&["init", "--quiet", "--initial-branch=main"], "Ana");
    git(
        &["commit", "--quiet", "--allow-empty", "-m", "Start"],
        "Ana",
    );
    git(&["tag", "v0.1.0"], "Ana");
    git(&["checkout", "--quiet", "-b", "search"], "Bo");
    git(
        &["commit", "--quiet", "--allow-empty", "-m", "Search"],
        "Bo",
    );
    git(&["checkout", "--quiet", "main"], "Ana");
    git(
        &["commit", "--quiet", "--allow-empty", "-m", "Fix the title"],
        "Ana",
    );
    git(
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "search",
            "-m",
            "Merge pull request #2 from bo/search",
            "-m",
            "Search a catalogue",
        ],
        "Ana",
    );
    git(&["tag", "v0.2.0"], "Ana");
    folder
}

#[test]
fn reads_a_release_from_git() {
    let folder = repository("release");
    let tag = tag_at(&folder, "HEAD").expect("git");
    assert_eq!(tag.as_deref(), Some("v0.2.0"));
    let from = tag_before(&folder, "HEAD", tag.as_deref()).expect("git");
    assert_eq!(from.as_deref(), Some("v0.1.0"));
    assert_eq!(
        tag_before(&folder, "HEAD", Some("v1.0.0"))
            .expect("git")
            .as_deref(),
        Some("v0.1.0"),
        "never the tag on --to itself, whatever the section is called"
    );
    assert_eq!(date_of(&folder, "HEAD").expect("git"), "2026-12-06");
    let found = changes(&commits(&folder, from.as_deref(), "HEAD").expect("git"));
    assert_eq!(texts(&found), ["Fix the title", "Search a catalogue (#2)"]);
    assert_eq!(everyone(&found), ["Ana", "Bo"]);
    assert_eq!(
        tag_before(&folder, "v0.1.0", Some("v0.1.0")).expect("git"),
        None,
        "the first release starts at the first commit"
    );
    assert_eq!(
        texts(&changes(&commits(&folder, None, "v0.1.0").expect("git"))),
        ["Start"]
    );
}

#[test]
fn reads_a_release_as_written() {
    let document = "# Changelog\n\n## v0.2.0 (2026-12-06)\n\nSearch, by hand.\n\n- Search\n\n## v0.1.0\n\n- One\n";
    assert_eq!(
        section(document, "v0.2.0").as_deref(),
        Some("Search, by hand.\n\n- Search\n")
    );
    assert_eq!(section(document, "v0.1.0").as_deref(), Some("- One\n"));
    assert_eq!(section(document, "v0.3.0"), None);
    assert_eq!(
        release("v0.2.0", "Two").body(),
        "- Two (Thanks Ana)\n",
        "notes without their heading"
    );
}

#[test]
fn thanks_each_change_by_github_account_when_known() {
    let mut merge = Commit {
        merged: vec![
            commit("Search", "", "Bo"),
            commit(
                "Results",
                "Co-authored-by: Cy <9+cy-diaz@users.noreply.github.com>",
                "Bo",
            ),
        ],
        ..commit(
            "Merge pull request #14 from bo/search",
            "Search a catalogue",
            "Ana",
        )
    };
    let mut direct = commit("Fix the title", "", "Ana");
    direct.author.email = "7+ana-lima@users.noreply.github.com".into();
    let mut found = vec![direct, std::mem::take(&mut merge)];
    with_logins(
        &mut found,
        &HashMap::from([("sha-Search".to_string(), "bo".to_string())]),
    );
    let release = Release {
        title: "v0.2.0".into(),
        date: None,
        changes: changes(&found),
    };
    assert_eq!(
        release.body(),
        "- Fix the title (Thanks @ana-lima)\n\
         - Search a catalogue (#14) (Thanks @bo and @cy-diaz)\n",
        "GitHub's answer, else a hidden address, names the account; one person once"
    );
}

#[test]
fn no_thanks_for_a_bot_alone() {
    let release = Release {
        title: "v0.2.0".into(),
        date: None,
        changes: changes(&[commit("Bump a crate", "", "dependabot[bot]")]),
    };
    assert_eq!(release.body(), "- Bump a crate\n");
    let mut found = vec![commit("Bump another", "", "Dependabot")];
    with_logins(
        &mut found,
        &HashMap::from([(
            "sha-Bump another".to_string(),
            "dependabot[bot]".to_string(),
        )]),
    );
    assert_eq!(changes(&found)[0].people[0].label(), "@dependabot[bot]");
    assert!(
        everyone(&changes(&found)).is_empty(),
        "a bot GitHub names by its account"
    );
}

#[test]
fn finds_the_repository_and_hidden_accounts() {
    use crate::changelog::github::{login_from_email, repository_of};
    for remote in [
        "git@github.com:Free-Ink/dessen-cli.git",
        "https://github.com/Free-Ink/dessen-cli",
        "https://github.com/Free-Ink/dessen-cli.git",
        "ssh://git@github.com/Free-Ink/dessen-cli.git",
    ] {
        assert_eq!(
            repository_of(remote).as_deref(),
            Some("Free-Ink/dessen-cli"),
            "{remote}"
        );
    }
    assert_eq!(repository_of("https://gitlab.com/someone/app"), None);
    assert_eq!(repository_of("https://github.com/someone"), None);
    assert_eq!(
        login_from_email("12345+someone@users.noreply.github.com").as_deref(),
        Some("someone")
    );
    assert_eq!(
        login_from_email("someone@users.noreply.github.com").as_deref(),
        Some("someone")
    );
    assert_eq!(login_from_email("someone@example.org"), None);
}

#[test]
fn asks_github_who_wrote_each_commit() {
    use std::io::Write;
    use std::net::{Ipv4Addr, TcpListener};
    use std::sync::{Arc, Mutex};

    use crate::changelog::github::logins;
    use crate::emulator::web::server::request::read_head;
    use crate::github::Client;

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("binds");
    let url = format!(
        "http://127.0.0.1:{}",
        listener.local_addr().expect("a port").port()
    );
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let head =
                String::from_utf8(read_head(&mut stream).unwrap_or_default()).unwrap_or_default();
            let path = head.split(' ').nth(1).unwrap_or("").to_owned();
            log.lock().unwrap().push(path.clone());
            // A full first page, then one more commit: dsn reads both.
            let commits: Vec<String> = if path.ends_with("&page=1") {
                (0..100)
                    .map(|index| {
                        format!(r#"{{ "sha": "a{index}", "author": {{ "login": "ana" }} }}"#)
                    })
                    .collect()
            } else {
                vec![
                    r#"{ "sha": "b", "author": { "login": "bo" } }"#.to_string(),
                    r#"{ "sha": "c", "author": null }"#.to_string(),
                ]
            };
            let list = format!("[{}]", commits.join(","));
            let body = if path.contains("/compare/") {
                format!(r#"{{ "commits": {list} }}"#)
            } else {
                list
            };
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
    });
    let client = Client::new(&url, None);
    let found = logins(&client, "o/r", Some("f"), "t").expect("answered");
    assert_eq!(found.len(), 101);
    assert_eq!(found.get("b").map(String::as_str), Some("bo"));
    assert_eq!(found.get("c"), None, "a commit GitHub ties to no account");
    let first = logins(&client, "o/r", None, "t").expect("answered");
    assert_eq!(first.len(), 101);
    assert_eq!(
        *asked.lock().unwrap(),
        [
            "/repos/o/r/compare/f...t?per_page=100&page=1",
            "/repos/o/r/compare/f...t?per_page=100&page=2",
            "/repos/o/r/commits?sha=t&per_page=100&page=1",
            "/repos/o/r/commits?sha=t&per_page=100&page=2",
        ]
    );
}
