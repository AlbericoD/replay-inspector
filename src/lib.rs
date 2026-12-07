#![forbid(unsafe_code)]

mod binary;
mod container;
mod network;
mod tracking;

pub use tracking::{ChestOpening, ChestReport, Position, UnknownOpening, UnknownReason};

use std::{
    fmt,
    io::{Read, Seek},
};

#[derive(Debug)]
pub enum ReplayError {
    Io(std::io::Error),
    Invalid(&'static str),
    Unsupported(&'static str),
    Limit(&'static str),
    Network {
        section: &'static str,
        packet: u64,
        source: Box<Self>,
    },
    Stream {
        offset: u64,
        source: Box<Self>,
    },
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "replay I/O: {e}"),
            Self::Invalid(context) => write!(f, "invalid replay: {context}"),
            Self::Unsupported(context) => write!(f, "unsupported replay: {context}"),
            Self::Limit(context) => write!(f, "replay size limit exceeded: {context}"),
            Self::Network {
                section,
                packet,
                source,
            } => write!(f, "network packet {packet}, {section}: {source}"),
            Self::Stream { offset, source } => write!(f, "stream chunk at byte {offset}: {source}"),
        }
    }
}

impl std::error::Error for ReplayError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Stream { source, .. } | Self::Network { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}

impl From<std::io::Error> for ReplayError {
    fn from(error: std::io::Error) -> Self {
        if error.kind() == std::io::ErrorKind::UnexpectedEof {
            Self::Invalid("unexpected end of file")
        } else {
            Self::Io(error)
        }
    }
}

/// Reads a complete local Fortnite 43.10 replay from the beginning of the source.
pub fn analyze_replay(input: impl Read + Seek) -> std::result::Result<ChestReport, ReplayError> {
    container::analyze(input)
}

type Result<T> = std::result::Result<T, ReplayError>;

mod storm;
pub use storm::{HeroResult, StormSummary};

/// Selects the reader independently of the input filename.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    Fortnite,
    HeroesOfTheStorm,
}

#[derive(Debug, serde::Serialize)]
#[serde(untagged)]
pub enum ReplayReport {
    Fortnite(ChestReport),
    HeroesOfTheStorm(StormSummary),
}

pub fn analyze_game(game: Game, input: impl Read + Seek) -> Result<ReplayReport> {
    match game {
        Game::Fortnite => analyze_replay(input).map(ReplayReport::Fortnite),
        Game::HeroesOfTheStorm => storm::analyze(input).map(ReplayReport::HeroesOfTheStorm),
    }
}
