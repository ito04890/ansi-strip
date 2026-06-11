mod strip;

use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let path = args
        .next()
        .ok_or_else(|| "usage: ansistrip <log.txt>".to_string())?;
    if args.next().is_some() {
        return Err("usage: ansistrip <log.txt>".to_string());
    }

    let file = File::open(&path).map_err(|err| format!("cannot open {path}: {err}"))?;
    let reader = BufReader::new(file);
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let mut total = 0usize;

    for line in reader.lines() {
        let line = line.map_err(|err| format!("cannot read {path}: {err}"))?;
        let result = strip::strip_ansi(&line);
        total += result.sequences;
        out.write_all(result.text.as_bytes())
            .map_err(|err| format!("cannot write stdout: {err}"))?;
        out.write_all(b"\n")
            .map_err(|err| format!("cannot write stdout: {err}"))?;
    }

    out.flush()
        .map_err(|err| format!("cannot flush stdout: {err}"))?;
    eprintln!("removed {total} ANSI sequences");
    Ok(())
}
