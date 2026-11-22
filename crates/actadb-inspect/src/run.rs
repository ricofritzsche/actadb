use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use actadb::EventReader;

use crate::inspect_error::InspectError;
use crate::record_line::record_line;

/// Prints an existing file's records in batches without changing stored data.
pub fn run() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.len() != 1 {
        eprintln!("usage: actadb-inspect <storage file>");
        return ExitCode::from(2);
    }

    let inspect = || -> Result<u64, InspectError> {
        let started = Instant::now();
        let mut last_progress = started;
        let reader = EventReader::open(Path::new(&arguments[0]))?;
        let mut output = io::stdout().lock();
        let mut position = 0;
        let mut count = 0;
        loop {
            let records = reader.records_after(position, 1000)?;
            if records.is_empty() {
                return Ok(count);
            }
            for record in records {
                writeln!(output, "{}", record_line(&record))?;
                position = record.position;
                count += 1;
            }
            output.flush()?;
            if last_progress.elapsed() >= Duration::from_secs(2) {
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
