//! Books seats at a desk. Several desks run as separate processes on one ActaDB file,
//! and every seat is booked only once.
//!
//! A desk reads lines from the keyboard. Every line is a seat.
//! Start 3 desks and the stream of events from the root of the repository:
//! `examples/seat-booking/run.sh`

#![forbid(unsafe_code)]

use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;

use actadb::{Commit, Event, EventStore, Query, StoreError};

const SEAT_BOOKED: &str = "SeatBooked";
const USAGE: &str = "usage: seat-booking <storage file> <desk name>\n\
    Start the example with examples/seat-booking/run.sh";

enum Booking {
    Booked { position: u64 },
    Taken { by: String },
    NotProcessed,
}

/// Reads all bookings, checks whether the seat is among them, and appends the booking
/// with the token of the read. The store refuses the append when another desk stored
/// a booking after the read. The desk then reads again.
fn book(store: &EventStore, desk: &str, seat: &str) -> Result<Booking, StoreError> {
    for _attempt in 1..=3 {
        let selection = store.query(&Query::event_types([SEAT_BOOKED]))?;
        let taken_by = selection.records.iter().find_map(|record| {
            let payload = String::from_utf8_lossy(&record.payload);
            let (booked_seat, by) = payload.split_once(" by ")?;
            (booked_seat == seat).then(|| by.to_owned())
        });
        if let Some(by) = taken_by {
            return Ok(Booking::Taken { by });
        }
        // The payload of the event is the seat and the desk, for example "A1 by desk 2".
        let seat_booked = Event {
            event_type: SEAT_BOOKED.to_owned(),
            payload: format!("{seat} by {desk}").into_bytes(),
        };
        match store.append(vec![seat_booked], Some(selection.token))? {
            Commit::Appended { first_position, .. } => {
                return Ok(Booking::Booked {
                    position: first_position,
                });
            }
            Commit::Conflict => println!("  conflict, reading again"),
        }
    }
    Ok(Booking::NotProcessed)
}

/// Opens the store and books one seat for every line it reads, until `quit` or the end of the input.
fn run(path: &str, desk: &str) -> io::Result<()> {
    let store = EventStore::open(Path::new(path)).map_err(io::Error::other)?;
    println!("{desk}");
    println!("Type a seat, press Enter.");
    println!("Type quit to end.");
    let mut lines = io::stdin().lock().lines();
    loop {
        print!("> ");
        io::stdout().flush()?;
        let Some(line) = lines.next() else {
            return Ok(());
        };
        let line = line?;
        let word = line.trim();
        if word.is_empty() {
            continue;
        }
        if word == "quit" {
            return Ok(());
        }
        if !word.chars().all(|c| c.is_ascii_alphanumeric()) {
            println!("  only letters and digits");
            continue;
        }
        let seat = word.to_uppercase();
        match book(&store, desk, &seat).map_err(io::Error::other)? {
            Booking::Booked { position } => println!("  booked {seat} at position {position}"),
            Booking::Taken { by } => println!("  taken {seat} by {by}"),
            Booking::NotProcessed => println!("  {seat} not processed, try again"),
        }
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [path, desk] = arguments.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match run(path, desk) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("seat-booking failed: {error}");
            ExitCode::FAILURE
        }
    }
}
