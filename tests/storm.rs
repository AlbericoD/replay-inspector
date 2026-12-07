use std::{io::Cursor, process::Command};

use replay_inspector::{Game, ReplayError, analyze_game};
use serde_json::{Value, json};

// Hand-encoded synthetic MPQ: user data at 16, archive at 512, one single-unit
// replay.details member. All labels and identifiers in it are invented.
const FIXTURE: &[u8] = include_bytes!("fixtures/summary.StormReplay");

fn inspect(bytes: &[u8]) -> Result<Value, ReplayError> {
    analyze_game(Game::HeroesOfTheStorm, Cursor::new(bytes))
        .map(|report| serde_json::to_value(report).unwrap())
}

#[test]
fn cli_exports_only_summary_fields() {
    let output = Command::new(env!("CARGO_BIN_EXE_replay-inspector"))
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/summary.StormReplay"
        ))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        json!({
            "map": "Synthetic Map", "build": 66488, "baseBuild": 66488, "durationSeconds": 10.0625,
            "heroes": [
                {"hero": "Synthetic Hero", "team": 0, "won": true},
                {"hero": null, "team": 1, "won": null}
            ]
        })
    );
}

#[test]
fn missing_details_preserves_header_information() {
    let mut data = FIXTURE.to_vec();
    data[512 + 24..512 + 28].copy_from_slice(&0u32.to_le_bytes()); // no hash entries
    let report = inspect(&data).unwrap();
    assert!(report["map"].is_null());
    assert_eq!(report["heroes"], json!([]));
    assert_eq!(report["build"], 66488);
}

#[test]
fn rejects_wrong_game_unknown_build_and_corrupt_data() {
    let mut data = FIXTURE.to_vec();
    let signature = data.windows(6).position(|s| s == b"Heroes").unwrap();
    data[signature] = b'X';
    assert!(matches!(inspect(&data), Err(ReplayError::Invalid(_))));

    // Version struct: tag 5 (base build), vint marker, encoded 66488.
    let base = FIXTURE
        .windows(5)
        .position(|b| b == [10, 9, 240, 142, 8])
        .unwrap();
    let mut data = FIXTURE.to_vec();
    data[base + 2] += 2;
    assert!(matches!(inspect(&data), Err(ReplayError::Unsupported(_))));
    for bad in [
        &b"wrong format"[..],
        &FIXTURE[..24],
        &FIXTURE[..FIXTURE.len() - 1],
    ] {
        assert!(inspect(bad).is_err());
    }
    let mut data = FIXTURE.to_vec();
    data[512 + 64] = 255; // invalid versioned structure in replay.details
    assert!(inspect(&data).is_err());
}
