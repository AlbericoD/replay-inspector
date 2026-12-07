use std::{
    env,
    fs::File,
    io::{self, Write},
    process::ExitCode,
};

use replay_inspector::{Game, analyze_game};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        eprintln!("Usage: replay-inspector <file.replay | file.StormReplay>");
        return ExitCode::from(2);
    };
    if path == "--help" || path == "-h" {
        println!("Usage: replay-inspector <file.replay | file.StormReplay>");
        return ExitCode::SUCCESS;
    }
    if args.next().is_some() {
        eprintln!("Usage: replay-inspector <file.replay | file.StormReplay>");
        return ExitCode::from(2);
    }
    let game = match std::path::Path::new(&path).extension() {
        Some(ext) if ext.eq_ignore_ascii_case("StormReplay") => Game::HeroesOfTheStorm,
        _ => Game::Fortnite,
    };
    let result = File::open(path)
        .map_err(replay_inspector::ReplayError::from)
        .and_then(|file| analyze_game(game, file));
    match result {
        Ok(report) => {
            let mut output = io::stdout().lock();
            if let Err(error) = serde_json::to_writer_pretty(&mut output, &report)
                .map_err(io::Error::other)
                .and_then(|()| writeln!(output))
                .and_then(|()| output.flush())
            {
                eprintln!("could not write JSON: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
