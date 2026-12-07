use std::io::{Read, Seek};

use hots_replay_parser::{
    ReplayFiles, Sections, decode::decode_replay_with, mpq::MpqArchive, summary::LOOPS_PER_SECOND,
};
use serde::Serialize;
use serde_json::Value;

use crate::{ReplayError, Result};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StormSummary {
    pub map: Option<String>,
    pub build: Option<u32>,
    pub base_build: u32,
    pub duration_seconds: Option<f64>,
    pub heroes: Vec<HeroResult>,
}

#[derive(Debug, Serialize)]
pub struct HeroResult {
    pub hero: Option<String>,
    pub team: Option<u32>,
    pub won: Option<bool>,
}

fn number(value: &Value) -> Option<u32> {
    value.as_u64()?.try_into().ok()
}

fn label(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned)
}

pub(super) fn analyze(mut input: impl Read + Seek) -> Result<StormSummary> {
    const LIMIT: u64 = 128 * 1024 * 1024;
    input.rewind()?;
    let mut bytes = Vec::new();
    input.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(ReplayError::Limit("StormReplay archive"));
    }
    let archive =
        MpqArchive::from_bytes(bytes).map_err(|_| ReplayError::Invalid("StormReplay archive"))?;
    let mut files = ReplayFiles {
        header: archive
            .user_data()
            .ok_or(ReplayError::Invalid("missing StormReplay header"))?
            .to_vec(),
        ..Default::default()
    };
    let mut sections = Sections {
        details: false,
        initdata: false,
        game_events: false,
        message_events: false,
        tracker_events: false,
        attribute_events: false,
    };
    let header = decode_replay_with(&files, sections)
        .map_err(|_| ReplayError::Invalid("StormReplay header"))?;
    if header.header["m_signature"]
        .as_str()
        .and_then(|s| s.split('\x1b').next())
        != Some("Heroes of the Storm replay")
    {
        return Err(ReplayError::Invalid("Heroes of the Storm signature"));
    }
    if header.is_fallback() {
        return Err(ReplayError::Unsupported("Heroes of the Storm base build"));
    }
    let mut summary = StormSummary {
        map: None,
        build: number(&header.header["m_version"]["m_build"]),
        base_build: header.base_build,
        duration_seconds: number(&header.header["m_elapsedGameLoops"])
            .map(|loops| f64::from(loops) / f64::from(LOOPS_PER_SECOND)),
        heroes: Vec::new(),
    };
    if let Some(details) = archive
        .read_file("replay.details")
        .map_err(|_| ReplayError::Invalid("StormReplay details block"))?
    {
        files.details = details;
        sections.details = true;
        let decoded = decode_replay_with(&files, sections)
            .map_err(|_| ReplayError::Invalid("StormReplay details"))?;
        summary.map = label(&decoded.details["m_title"]);
        if let Some(players) = decoded.details["m_playerList"].as_array() {
            for player in players {
                if number(&player["m_observe"]).is_some_and(|v| v != 0) {
                    continue;
                }
                summary.heroes.push(HeroResult {
                    hero: label(&player["m_hero"]),
                    team: number(&player["m_teamId"]),
                    won: match number(&player["m_result"]) {
                        Some(1) => Some(true),
                        Some(2) => Some(false),
                        _ => None,
                    },
                });
            }
        }
    }
    Ok(summary)
}
