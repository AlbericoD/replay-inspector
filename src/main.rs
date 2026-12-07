use std::{
    env,
    fs::File,
    io::{self, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        eprintln!("Usage: fortnite-replay-chests <file.replay>");
        return ExitCode::from(2);
    };
    if path == "--help" || path == "-h" {
        println!("Usage: fortnite-replay-chests <file.replay>");
        return ExitCode::SUCCESS;
    }
    if args.next().is_some() {
        eprintln!("Usage: fortnite-replay-chests <file.replay>");
        return ExitCode::from(2);
    }
    let result = File::open(path)
        .map_err(fortnite_replay_chests::ReplayError::from)
        .and_then(fortnite_replay_chests::analyze_replay);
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
