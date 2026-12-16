use std::process::Command;

#[test]
fn prints_the_project_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_nifi-rs"))
        .output()
        .expect("failed to start nifi-rs");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout must be valid UTF-8");
    let version = concat!("nifi-rs ", env!("CARGO_PKG_VERSION"));
    assert_eq!(stdout.lines().next(), Some(version));
}
