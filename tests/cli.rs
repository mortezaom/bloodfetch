use std::process::Command;

#[test]
fn version() {
    let output = Command::new(env!("CARGO_BIN_EXE_bloodfetch"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        concat!("bloodfetch ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
    );
}
#[test]
fn pipe_is_plain() {
    let output = Command::new(env!("CARGO_BIN_EXE_bloodfetch"))
        .env_remove("NO_COLOR")
        .output()
        .unwrap();
    assert!(output.status.success());
    let s = String::from_utf8(output.stdout).unwrap();
    assert!(!s.contains('\x1b'));
    assert!(s.contains("kernel    "));
    assert!(s.ends_with("\n\n"));
}
