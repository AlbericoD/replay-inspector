use std::{
    env,
    fs::File,
    io::{self, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        eprintln!("Usage: chest-replay-reader <file.replay>");
        return ExitCode::from(2);
    };
    if path == "--help" || path == "-h" {
        println!("Usage: chest-replay-reader <file.replay>");
        return ExitCode::SUCCESS;
    }
    if args.next().is_some() {
        eprintln!("Usage: chest-replay-reader <file.replay>");
        return ExitCode::from(2);
    }
    let result = File::open(path)
        .map_err(chest_replay_reader::ReplayError::from)
        .and_then(chest_replay_reader::analyze_replay);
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
