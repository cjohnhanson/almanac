//! `skills/list` over stdio, through the MCP library. The unit tests in
//! `src/serve.rs` call the handler's parts directly, so they stay green
//! when the library refuses the request before the handler sees it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// Start `almanac serve` on a library with one skill, send one request
/// after the handshake, and return the response.
fn answer(method: &str) -> Value {
    let base = tempfile::tempdir().expect("temporary directory");
    let library = base.path().join("library");
    let home = base.path().join("home");
    let skill = library.join("skills/writing");
    std::fs::create_dir_all(&skill).expect("skill directory");
    std::fs::create_dir(&home).expect("home directory");
    std::fs::write(library.join("almanac.yml"), "library: skills\nskills: []\n").expect("manifest");
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: writing\ndescription: How to write.\n---\n\n# Writing\n",
    )
    .expect("SKILL.md");

    let mut server = Command::new(env!("CARGO_BIN_EXE_almanac"))
        .arg("serve")
        .current_dir(&library)
        .env("HOME", &home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("almanac serve starts");
    let mut requests = server.stdin.take().expect("stdin");
    for message in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"},
        }}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": method}),
    ] {
        writeln!(requests, "{message}").expect("server reads");
    }
    let response = BufReader::new(server.stdout.take().expect("stdout"))
        .lines()
        .map(|line| serde_json::from_str::<Value>(&line.expect("a line")).expect("JSON"))
        .find(|response| response["id"] == 2);
    // The end of its input stops the server.
    drop(requests);
    server.wait().expect("almanac serve stops");
    response.expect("a response to the request")
}

#[test]
fn skills_list_answers_with_the_default_surfaces() {
    let response = answer("skills/list");
    assert_eq!(
        response["result"]["skills"][0]["uri"], "skill://writing/SKILL.md",
        "{response}"
    );
}
