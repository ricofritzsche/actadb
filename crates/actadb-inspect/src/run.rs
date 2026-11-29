use std::io::{self, Write};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

use actadb::EventReader;

use crate::arguments::Arguments;
use crate::inspect_error::InspectError;
use crate::record_line::record_line;

const FOLLOW_PAUSE: Duration = Duration::from_millis(200);

/// Prints an existing file's records in batches without changing stored data. With `--follow`
/// it then waits and prints every new record, until the process is stopped.
pub fn run() -> ExitCode {
    let Some(arguments) = Arguments::parse(std::env::args_os().skip(1).collect()) else {
        eprintln!("usage: actadb-inspect <storage file> [--follow]");
        return ExitCode::from(2);
    };

    let inspect = || -> Result<u64, InspectError> {
        let started = Instant::now();
        let mut last_progress = started;
        let reader = EventReader::open(&arguments.path)?;
        let mut output = io::stdout().lock();
        let mut position = 0;
        let mut count = 0;
        let mut following = false;
        loop {
            let records = reader.records_after(position, 1000)?;
            if records.is_empty() {
                if !arguments.follow {
                    return Ok(count);
                }
                if !following {
                    eprintln!(
                        "phase=follow records={count} elapsed={:.1}s",
                        started.elapsed().as_secs_f64()
                    );
                    following = true;
                }
                thread::sleep(FOLLOW_PAUSE);
                continue;
            }
            for record in records {
                writeln!(output, "{}", record_line(&record))?;
                position = record.position;
                count += 1;
            }
            output.flush()?;
            if !following && last_progress.elapsed() >= Duration::from_secs(2) {
                eprintln!(
                    "phase=inspect records={count} elapsed={:.1}s",
                    started.elapsed().as_secs_f64()
                );
                last_progress = Instant::now();
            }
        }
    };

    match inspect() {
        Ok(count) => {
            eprintln!("records={count}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("inspect_failed error={error}");
            ExitCode::FAILURE
        }
    }
}
