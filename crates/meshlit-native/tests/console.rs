// SPDX-License-Identifier: Apache-2.0
use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn commands_recover_and_preserve_message_text() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_meshlit-native"))
        .arg("console")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"/sum 2 3\n/missing\n/audio two  words\n/sum 3 4\n")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        ["5", "two  words", "7"]
    );
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("Unknown or incomplete"));
}
