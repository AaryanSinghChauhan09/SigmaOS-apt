use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_apt_dir() -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sigmaos_apt_test_{nanos}"));
    fs::create_dir_all(dir.join("sources.list.d")).expect("create temp apt dir");
    dir
}

#[test]
fn cli_help_and_deb822_sources_discovery() {
    // Arrange
    let dir = temp_apt_dir();
    fs::write(
        dir.join("sources.list.d/sigma.sources"),
        "Types: deb\nURIs: https://repo.sigmaos.org/debian\nSuites: stable\nComponents: main\n",
    )
    .expect("write deb822 sources");
    let state_dir = dir.join("state");
    fs::create_dir_all(&state_dir).expect("create state dir");
    let bin = env!("CARGO_BIN_EXE_sigmaos-apt");

    // Act
    let help_out = Command::new(bin)
        .arg("--help")
        .env("XDG_STATE_HOME", &state_dir)
        .output()
        .expect("run --help");
    let src_out = Command::new(bin)
        .arg("sources")
        .arg(&dir)
        .env("XDG_STATE_HOME", &state_dir)
        .output()
        .expect("run sources");
    let _ = fs::remove_dir_all(&dir);

    // Assert
    assert!(help_out.status.success());
    assert!(String::from_utf8_lossy(&help_out.stdout).contains("sources [dir]"));

    assert!(src_out.status.success());
    let stdout = String::from_utf8_lossy(&src_out.stdout);
    assert!(stdout.contains("deb https://repo.sigmaos.org/debian stable main"));
    assert!(stdout.contains("1 source(s) configured"));
}

#[test]
fn cli_rejects_unknown_command() {
    // Arrange
    let dir = temp_apt_dir();
    let bin = env!("CARGO_BIN_EXE_sigmaos-apt");

    // Act
    let out = Command::new(bin)
        .arg("nonexistent-subcommand")
        .env("XDG_STATE_HOME", &dir)
        .output()
        .expect("run cli");
    let _ = fs::remove_dir_all(&dir);

    // Assert
    assert!(!out.status.success());
}
