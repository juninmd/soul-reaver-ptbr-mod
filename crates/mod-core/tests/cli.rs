//! Command-line contract of `srmod`: what it accepts, says and returns.

use std::process::{Command, Output};

const COMMANDS: [&str; 14] = [
    "inspect",
    "components",
    "apply",
    "restore",
    "assets-apply",
    "assets-restore",
    "video-apply",
    "video-restore",
    "graphics-apply",
    "graphics-restore",
    "textures-apply",
    "textures-restore",
    "ui-apply",
    "ui-restore",
];

fn srmod(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_srmod"))
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn help_lists_every_command_on_stdout() {
    for flag in ["--help", "-h", "help"] {
        let output = srmod(&[flag]);
        assert_eq!(output.status.code(), Some(0));
        let help = text(&output.stdout);
        for command in COMMANDS {
            assert!(
                help.contains(&format!("  {command} <JOGO>")),
                "{command}: {help}"
            );
        }
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn version_and_command_help_succeed() {
    let version = srmod(&["--version"]);
    assert_eq!(version.status.code(), Some(0));
    assert_eq!(
        text(&version.stdout).trim(),
        format!("srmod {}", env!("CARGO_PKG_VERSION"))
    );
    let help = srmod(&["graphics-apply", "--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(
        text(&help.stdout).contains("srmod graphics-apply <JOGO> <PASTA_GRAPHICS> [widescreen]")
    );
}

#[test]
fn a_mistyped_command_line_exits_2_and_names_the_problem() {
    for (args, problem) in [
        (&["aply", "game"][..], "comando desconhecido: 'aply'"),
        (&["apply", "game"], "apply: faltou <MANIFESTO>"),
        (&["restore"], "restore: faltou <JOGO>"),
        (
            &["restore", "game", "extra"],
            "restore: argumento não reconhecido: 'extra'",
        ),
        (
            &["graphics-apply", "game", "dir", "widescrean"],
            "graphics-apply: argumento não reconhecido: 'widescrean'",
        ),
        (
            &["graphics-apply", "game", "dir", "widescreen", "widescreen"],
            "graphics-apply: argumento não reconhecido: 'widescreen'",
        ),
        (
            &["apply", "game", "--dry-run"],
            "apply: argumento não reconhecido: '--dry-run'",
        ),
    ] {
        let output = srmod(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(text(&output.stderr).contains(problem), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
    assert_eq!(srmod(&[]).status.code(), Some(2));
}

#[test]
fn every_command_reaches_its_operation_and_fails_without_a_game() {
    let root = tempfile::tempdir().unwrap();
    let game = root.path().join("vazia");
    std::fs::create_dir(&game).unwrap();
    let game = game.to_str().unwrap();
    for command in COMMANDS {
        let args: Vec<&str> = match command {
            "apply" => vec![command, game, "m.json"],
            "graphics-apply" => vec![command, game, "graphics", "--widescreen"],
            name if name.ends_with("-apply") => vec![command, game, "m.json", "backups"],
            _ => vec![command, game],
        };
        let output = srmod(&args);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{args:?}: {}",
            text(&output.stderr)
        );
    }
    assert_eq!(std::fs::read_dir(game).unwrap().count(), 0);
}
