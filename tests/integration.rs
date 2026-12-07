mod fixtures;

use std::{io::Cursor, process::Command};

use fixtures::{Options, sample};
use fortnite_replay_chests::{Position, ReplayError, UnknownReason, analyze_replay};

#[test]
fn reports_local_and_unknown_without_including_other_player_or_closed_chest() {
    let report = analyze_replay(Cursor::new(sample(Options::default()))).unwrap();
    assert_eq!(report.local.len(), 1);
    assert_eq!(report.local[0].time_ms, 2000.0);
    assert_eq!(
        report.local[0].position,
        Some(Position {
            x: 100.,
            y: 200.,
            z: 300.
        })
    );
    assert_eq!(report.unknown.len(), 1);
    assert_eq!(report.unknown[0].opening.time_ms, 5000.0);
    assert_eq!(
        report.unknown[0].reason,
        UnknownReason::MissingSearchingPawn
    );
}

#[test]
fn encrypted_compressed_replay_produces_the_same_report() {
    let encrypted = sample(Options {
        encrypted_compressed: true,
        ..Options::default()
    });
    let basic = sample(Options::default());
    assert_eq!(
        analyze_replay(Cursor::new(encrypted)).unwrap(),
        analyze_replay(Cursor::new(basic)).unwrap(),
    );
}

#[test]
fn does_not_export_a_location_that_was_never_observed() {
    let fixture = sample(Options {
        omit_local_position: true,
        ..Options::default()
    });
    let report = analyze_replay(Cursor::new(fixture)).unwrap();
    assert_eq!(report.local[0].position, None);
    assert_eq!(report.local[0].opener_position, None);
}

#[test]
fn conflicting_interaction_is_unknown() {
    let fixture = sample(Options {
        conflict: true,
        ..Options::default()
    });
    let report = analyze_replay(Cursor::new(fixture)).unwrap();
    assert!(report.local.is_empty());
    assert_eq!(report.unknown.len(), 2);
    assert_eq!(
        report.unknown[0].reason,
        UnknownReason::ConflictingSearchingPawn
    );
}

#[test]
fn rejects_a_truncated_replay() {
    let mut fixture = sample(Options::default());
    fixture.pop();
    let error = analyze_replay(Cursor::new(fixture)).unwrap_err();
    assert!(matches!(
        error,
        ReplayError::Invalid("chunk extends past end of replay")
    ));
}

#[test]
fn cli_produces_json_on_stdout() {
    let directory = std::env::temp_dir().join(format!("frc-cli-test-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("synthetic.replay");
    std::fs::write(&path, sample(Options::default())).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_fortnite-replay-chests"))
        .arg(&path)
        .output();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(directory).unwrap();
    let result = result.unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let output: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(output["local"][0]["timeMs"], 2000.0);
    assert_eq!(output["unknown"][0]["reason"], "missing_searching_pawn");
    assert!(result.stderr.is_empty());
}
