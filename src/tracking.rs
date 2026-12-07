use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{ReplayError, Result};

const SEARCH_WINDOW_MS: f64 = 250.0;
const MAX_OPENINGS: usize = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Position {
    pub(crate) fn from_components([x, y, z]: [f64; 3]) -> Option<Self> {
        [x, y, z]
            .iter()
            .all(|value| value.is_finite() && value.abs() < 20_000_000.0)
            .then_some(Self { x, y, z })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChestOpening {
    pub time_ms: f64,
    pub position: Option<Position>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opener_position: Option<Position>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnknownReason {
    MissingSearchingPawn,
    ConflictingSearchingPawn,
    UnresolvedPlayerState,
    UnresolvedRecorder,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnknownOpening {
    #[serde(flatten)]
    pub opening: ChestOpening,
    pub reason: UnknownReason,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChestReport {
    pub schema_version: u32,
    pub coordinate_space: String,
    pub local: Vec<ChestOpening>,
    pub unknown: Vec<UnknownOpening>,
}

#[derive(Default)]
pub(crate) struct Update {
    pub searched: Option<bool>,
    pub animation: Option<u32>,
    pub searcher: Option<u32>,
    pub destroyed: bool,
    pub recorder: Option<u32>,
    pub player_state: Option<u32>,
    pub movement: Option<Position>,
}

#[derive(Default)]
struct Chest {
    observed: bool,
    searched: Option<bool>,
    animation: Option<u32>,
    search: Option<Search>,
    recent_opening: Option<usize>,
}

#[derive(Clone, Copy)]
struct Search {
    pawn: u32,
    time: f64,
    conflicting: bool,
}

struct ObservedOpening {
    event: ChestOpening,
    search: Option<Search>,
    pawn_position: Option<Position>,
}

#[derive(Default)]
pub(crate) struct Tracker {
    chests: HashMap<u64, Chest>,
    players: HashMap<u32, Option<u32>>,
    pawn_locations: HashMap<u32, (f64, Position)>,
    recorder: Option<u32>,
    recorder_conflict: bool,
    openings: Vec<ObservedOpening>,
}

impl Tracker {
    pub fn remember_location(&mut self, pawn: u32, time: f64, position: Position) {
        self.pawn_locations.insert(pawn, (time, position));
    }

    pub fn remember_recorder(&mut self, state: u32) {
        if state != 0 {
            self.recorder_conflict |= self.recorder.is_some_and(|prior| prior != state);
            self.recorder = Some(state);
        }
    }

    pub fn remember_pawn(&mut self, pawn: u32, state: u32) {
        if pawn != 0 && state != 0 {
            self.players
                .entry(pawn)
                .and_modify(|prior| {
                    if *prior != Some(state) {
                        *prior = None;
                    }
                })
                .or_insert(Some(state));
        }
    }

    pub fn close(&mut self, epoch: u64) {
        self.chests.remove(&epoch);
    }

    pub fn chest(
        &mut self,
        epoch: u64,
        time: f64,
        position: Option<Position>,
        update: Update,
    ) -> Result<()> {
        let chest = self.chests.entry(epoch).or_default();
        if chest
            .search
            .is_some_and(|search| time - search.time > SEARCH_WINDOW_MS)
        {
            chest.search = None;
        }
        let previous_search = chest.search;
        if let Some(pawn) = update.searcher {
            chest.search = (pawn != 0).then_some(Search {
                pawn,
                time,
                conflicting: previous_search
                    .is_some_and(|prior| prior.pawn != pawn || prior.conflicting),
            });
        }

        let flag_changed = update.searched == Some(true) && chest.searched != Some(true);
        let counter_incremented = update.animation.is_some_and(|value| {
            value > chest.animation.unwrap_or_default()
                && (chest.animation.is_some() || chest.searched != Some(true))
        });
        let is_opening =
            chest.observed && !update.destroyed && (flag_changed || counter_incremented);
        if is_opening {
            let duplicate = chest
                .recent_opening
                .is_some_and(|index| time - self.openings[index].event.time_ms <= SEARCH_WINDOW_MS);
            if !duplicate {
                if self.openings.len() >= MAX_OPENINGS {
                    return Err(ReplayError::Limit("number of chest openings"));
                }
                chest.recent_opening = Some(self.openings.len());
                self.openings.push(ObservedOpening {
                    event: ChestOpening {
                        time_ms: time,
                        position,
                        opener_position: None,
                    },
                    search: chest.search.or_else(|| {
                        // A zero field in the opening update can clear the completed search.
                        (update.searcher == Some(0) && update.searched == Some(true))
                            .then_some(previous_search)
                            .flatten()
                    }),
                    pawn_position: None,
                });
                chest.search = None;
            }
        }

        if !update.destroyed
            && let Some(search) = chest.search
            && let Some(index) = chest.recent_opening
        {
            let opening = &mut self.openings[index];
            if time - opening.event.time_ms <= SEARCH_WINDOW_MS {
                opening.search = Some(match opening.search {
                    Some(prior) => Search {
                        conflicting: search.conflicting
                            || prior.conflicting
                            || search.pawn != prior.pawn,
                        ..prior
                    },
                    None => search,
                });
                chest.search = None;
            }
        }
        if let Some(index) = chest.recent_opening {
            let opening = &mut self.openings[index];
            if let Some(search) = opening.search
                && let Some(&(observed, position)) = self.pawn_locations.get(&search.pawn)
                && (0.0..=1_000.0).contains(&(opening.event.time_ms - observed))
            {
                opening.pawn_position = Some(position);
            }
        }
        if update.destroyed {
            chest.search = None;
            chest.recent_opening = None;
        }
        chest.observed = true;
        chest.searched = update.searched.or(chest.searched);
        chest.animation = update.animation.or(chest.animation);
        Ok(())
    }

    pub fn finish(mut self) -> ChestReport {
        let mut report = ChestReport {
            schema_version: 1,
            coordinate_space: "unreal-cm".into(),
            local: Vec::new(),
            unknown: Vec::new(),
        };
        self.openings
            .sort_by(|a, b| a.event.time_ms.total_cmp(&b.event.time_ms));
        for mut opening in self.openings {
            let reason = match opening.search {
                None => UnknownReason::MissingSearchingPawn,
                Some(search) if search.conflicting => UnknownReason::ConflictingSearchingPawn,
                Some(search) => match self.players.get(&search.pawn).copied().flatten() {
                    None => UnknownReason::UnresolvedPlayerState,
                    Some(_) if self.recorder_conflict || self.recorder.is_none() => {
                        UnknownReason::UnresolvedRecorder
                    }
                    Some(state) => {
                        if self.recorder == Some(state) {
                            if opening.event.position.is_none() {
                                opening.event.opener_position = opening.pawn_position;
                            }
                            report.local.push(opening.event);
                        }
                        continue;
                    }
                },
            };
            report.unknown.push(UnknownOpening {
                opening: opening.event,
                reason,
            });
        }
        report
    }
}
