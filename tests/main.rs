//! Integration tests for the `jiggy` binary.
//!
//! They only cover Linux-specific behavior, so they're only built on Linux.

#[cfg(test)]
#[cfg(target_os = "linux")]
mod tests {
    use std::process::Command;
    use std::str;

    /// Absolute path to the compiled `jiggy` binary under test.
    const BIN: &str = env!("CARGO_BIN_EXE_jiggy");

    #[test]
    fn missing_display_is_reported_as_an_error() {
        for display in [None, Some("")] {
            let mut command = Command::new(BIN);
            match display {
                Some(value) => command.env("DISPLAY", value),
                None => command.env_remove("DISPLAY"),
            };
            let output = command.output().expect("failed to run jiggy");
            let stderr = str::from_utf8(&output.stderr).expect("stderr is not UTF-8");

            assert_eq!(
                output.status.code(),
                Some(1),
                "jiggy should exit with an error, not crash, when DISPLAY is {display:?}: {stderr}"
            );
            assert!(
                stderr
                    .lines()
                    .any(|line| line == "[!] Error: no X display available (DISPLAY is not set)"),
                "stderr should explain that no X display is available, got: {stderr}"
            );
        }
    }
}
