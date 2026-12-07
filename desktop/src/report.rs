use std::{collections::BTreeMap, fs::File, path::Path};

use replay_inspector::{
    ChestOpening, Game, ReplayError, ReplayReport, UnknownReason, analyze_game,
};

pub struct ViewReport {
    pub game: &'static str,
    pub title: String,
    pub detail: String,
    pub rows: Vec<Row>,
}

pub enum Row {
    Section(String),
    Entry(String, String),
    Empty(&'static str),
}

pub fn read(path: &Path) -> Result<ViewReport, &'static str> {
    let ext = path.extension().unwrap_or_default();
    let game = if ext.eq_ignore_ascii_case("replay") {
        Game::Fortnite
    } else if ext.eq_ignore_ascii_case("StormReplay") {
        Game::HeroesOfTheStorm
    } else {
        return Err("Choose a Fortnite .replay or a Heroes of the Storm .StormReplay file.");
    };
    let file = File::open(path).map_err(|_| "Check that the file exists and you can read it.")?;
    let report = analyze_game(game, file).map_err(|error| match error {
        ReplayError::Unsupported(_) => {
            "This replay version is unsupported. Try a replay from a supported build."
        }
        ReplayError::Limit(_) => {
            "This replay exceeds the reader’s limits. Try a smaller recording."
        }
        _ => "Check that the recording is complete and its extension matches the game.",
    })?;
    Ok(present(report))
}

fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn opening(entry: &ChestOpening, reason: Option<UnknownReason>) -> Row {
    let ms = entry.time_ms.round() as u64;
    let time = format!("{}.{:03}", clock(ms / 1000), ms % 1000);
    let position = match (entry.position, entry.opener_position) {
        (Some(p), _) => format!("Chest   ({}, {}, {}) cm", p.x, p.y, p.z),
        (None, Some(p)) => format!("Opener   ({}, {}, {}) cm", p.x, p.y, p.z),
        _ => "Position unavailable".into(),
    };
    let label = match reason {
        Some(UnknownReason::MissingSearchingPawn) => "No searcher recorded",
        Some(UnknownReason::ConflictingSearchingPawn) => "Conflicting searchers",
        Some(UnknownReason::UnresolvedPlayerState) => "Player state unresolved",
        Some(UnknownReason::UnresolvedRecorder) => "Recorder unresolved",
        None => return Row::Entry(time, position),
    };
    Row::Entry(format!("{time}  ·  {label}"), position)
}

fn present(report: ReplayReport) -> ViewReport {
    let mut rows = Vec::new();
    match report {
        ReplayReport::HeroesOfTheStorm(report) => {
            let duration = report
                .duration_seconds
                .map(|s| clock(s.floor() as u64))
                .unwrap_or_else(|| "Unavailable".into());
            let build = report
                .build
                .map(|n| n.to_string())
                .unwrap_or_else(|| "Unavailable".into());
            let mut teams = BTreeMap::new();
            for hero in report.heroes {
                teams.entry(hero.team).or_insert_with(Vec::new).push(hero);
            }
            if teams.is_empty() {
                rows.push(Row::Empty("No heroes recorded."));
            }
            for (team, heroes) in teams {
                rows.push(Row::Section(
                    team.map(|id| format!("Team {id}"))
                        .unwrap_or_else(|| "Team unavailable".into()),
                ));
                for hero in heroes {
                    let result = match hero.won {
                        Some(true) => "Victory",
                        Some(false) => "Defeat",
                        None => "Result unavailable",
                    };
                    rows.push(Row::Entry(
                        hero.hero.unwrap_or_else(|| "Hero unavailable".into()),
                        result.into(),
                    ));
                }
            }
            ViewReport {
                game: "Heroes of the Storm",
                title: report.map.unwrap_or_else(|| "Map unavailable".into()),
                detail: format!("Duration   {duration}     ·     Build   {build}"),
                rows,
            }
        }
        ReplayReport::Fortnite(report) => {
            let local = report.local.len();
            let unknown = report.unknown.len();
            rows.push(Row::Section(format!("Local openings   ·   {local}")));
            rows.extend(report.local.iter().map(|item| opening(item, None)));
            if local == 0 {
                rows.push(Row::Empty("No openings attributed to the recorder."));
            }
            rows.push(Row::Section(format!("Unresolved openings   ·   {unknown}")));
            rows.extend(
                report
                    .unknown
                    .iter()
                    .map(|item| opening(&item.opening, Some(item.reason))),
            );
            if unknown == 0 {
                rows.push(Row::Empty("No unresolved openings."));
            }
            ViewReport {
                game: "Fortnite",
                title: "Chest openings".into(),
                detail: "Replay time   ·   Unreal coordinates (X, Y, Z)".into(),
                rows,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_storm_replay_groups_recorded_teams_and_keeps_unknowns() {
        let view = read(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/fixtures/summary.StormReplay"
        )))
        .unwrap();
        assert_eq!(view.title, "Synthetic Map");
        assert!(matches!(view.rows.as_slice(),
            [Row::Section(a), Row::Entry(hero, win), Row::Section(b), Row::Entry(missing, unknown)]
            if a == "Team 0" && hero == "Synthetic Hero" && win == "Victory"
                && b == "Team 1" && missing == "Hero unavailable" && unknown == "Result unavailable"));
    }

    #[test]
    fn unresolved_opening_labels_opener_coordinates() {
        let entry = ChestOpening {
            time_ms: 60001.,
            position: None,
            opener_position: Some(replay_inspector::Position {
                x: 1.,
                y: 2.,
                z: 3.,
            }),
        };
        let Row::Entry(label, pos) = opening(&entry, Some(UnknownReason::UnresolvedRecorder))
        else {
            panic!()
        };
        assert_eq!(label, "1:00.001  ·  Recorder unresolved");
        assert_eq!(pos, "Opener   (1, 2, 3) cm");
    }
}
