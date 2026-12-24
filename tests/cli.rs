use std::process::Command;

fn run_cli(args: &[&str]) -> std::process::Output {
    let result = Command::new(env!("CARGO_BIN_EXE_gh-starry"))
        .args(args)
        .env_remove("GITHUB_TOKEN")
        .env_remove("GH_TOKEN")
        .output();
    assert!(
        result.is_ok(),
        "failed to execute gh-starry binary: {result:?}"
    );
    match result {
        Ok(output) => output,
        Err(err) => panic!("failed to execute gh-starry binary: {err}"),
    }
}

#[test]
fn help_flags_and_subcommand_exit_zero() {
    for args in [&["--help"][..], &["-h"][..], &["help"][..]] {
        let output = run_cli(args);
        assert!(output.status.success(), "expected exit 0 for {args:?}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stdout.contains("USAGE:"));
        assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
        assert!(stderr.is_empty());
    }
}

#[test]
fn update_help_variants_exit_zero() {
    for args in [
        &["update", "--help"][..],
        &["update", "-h"][..],
        &["-u", "-h"][..],
        &["--update", "--help"][..],
    ] {
        let output = run_cli(args);
        assert!(output.status.success(), "expected exit 0 for {args:?}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("gh-starry update"));
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
}

#[test]
fn version_flags_and_subcommand_exit_zero() {
    let expected = format!("gh-starry {}\n", env!("CARGO_PKG_VERSION"));
    for args in [
        &["--version"][..],
        &["-V"][..],
        &["-v"][..],
        &["version"][..],
    ] {
        let output = run_cli(args);
        assert!(output.status.success(), "expected exit 0 for {args:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    }
}

#[test]
fn invalid_arguments_exit_two_with_stderr_hint() {
    for args in [
        &["--unknown"][..],
        &["foo"][..],
        &["update", "--unknown"][..],
        &["--version", "extra"][..],
    ] {
        let output = run_cli(args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "expected exit 2 for {args:?}"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("gh-starry --help"));
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    }
}
