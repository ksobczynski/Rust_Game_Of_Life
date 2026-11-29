use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_p1"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("nie udało się uruchomić binarki")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn zero_iterations_succeeds() {
    let o = run(&["-i", "0"]);
    assert!(o.status.success(), "{}", stderr(&o));
}

#[test]
fn every_rule_runs_one_generation() {
    for rule in ["life", "brians-brain", "langton"] {
        let o = run(&["-r", rule, "-i", "1", "-d", "0", "-w", "5", "-H", "5"]);
        assert!(o.status.success(), "{rule}: {}", stderr(&o));
        assert!(stdout(&o).contains("Pokolenie: 0"), "{rule}");
    }
}

#[test]
fn pattern_is_printed_centered() {
    let o = run(&[
        "--pattern",
        "patterns/life/life_blinker.txt",
        "-w",
        "5",
        "-H",
        "3",
        "-i",
        "1",
        "-d",
        "0",
    ]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(
        stdout(&o).contains(".....\n.###.\n.....\n"),
        "{}",
        stdout(&o)
    );
}

#[test]
fn missing_pattern_fails_with_message() {
    let o = run(&["--pattern", "nie_istnieje.txt", "-i", "1"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).starts_with("Error: I/O error"), "{}", stderr(&o));
}

#[test]
fn pattern_too_big_fails() {
    let o = run(&[
        "--pattern",
        "patterns/life/life_gosper_gun.txt",
        "-w",
        "10",
        "-H",
        "10",
    ]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).starts_with("Error:"), "{}", stderr(&o));
}

#[test]
fn invalid_argument_exits_with_2() {
    let o = run(&["-w", "0"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
}

#[test]
fn help_exits_with_0() {
    let o = run(&["--help"]);
    assert!(o.status.success());
    assert!(stdout(&o).contains("--pattern"));
}
