//! Registers every email address only once, in 2 ways.
//!
//! Way 1 reads all registered addresses for every request.
//! Way 2 keeps the addresses it has read and reads only the new ones for a later request.
//! The last part shows the condition of an append, which makes both ways safe.
//!
//! Run it from the root of the repository: `cargo run --release -p unique-email`

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::time::Instant;

use actadb::{Checkpoint, Commit, Event, EventStore, Query, StoreError};

const EMAIL_REGISTERED: &str = "EmailRegistered";
const ALREADY_REGISTERED: usize = 100_000;

#[derive(Debug)]
enum Registration {
    Registered,
    Taken,
    NotProcessed,
}

/// What way 2 keeps between 2 requests: the addresses it has read and the checkpoint of its last read.
struct KnownEmails {
    emails: BTreeSet<Vec<u8>>,
    checkpoint: Option<Checkpoint>,
}

/// The event that is stored for a registered address. Its payload is the address.
fn registered(email: &str) -> Event {
    Event {
        event_type: EMAIL_REGISTERED.to_string(),
        payload: email.as_bytes().to_vec(),
    }
}

/// Way 1: reads all registered addresses and appends if the address is not among them.
/// Returns the result and the number of records it read.
fn register_with_full_read(
    store: &EventStore,
    email: &str,
) -> Result<(Registration, usize), StoreError> {
    let mut records_read = 0;
    for _attempt in 1..=3 {
        let selection = store.query(&Query::event_types([EMAIL_REGISTERED]))?;
        records_read += selection.records.len();
        let taken = selection
            .records
            .iter()
            .any(|record| record.payload == email.as_bytes());
        if taken {
            return Ok((Registration::Taken, records_read));
        }
        match store.append(vec![registered(email)], Some(selection.token))? {
            Commit::Appended { .. } => return Ok((Registration::Registered, records_read)),
            Commit::Conflict => continue,
        }
    }
    Ok((Registration::NotProcessed, records_read))
}

/// Way 2: reads only the addresses stored after the checkpoint, adds them to the kept ones,
/// and appends if the address is not among them. Returns the result and the number of records it read.
fn register_with_kept_emails(
    store: &EventStore,
    known: &mut KnownEmails,
    email: &str,
) -> Result<(Registration, usize), StoreError> {
    let mut records_read = 0;
    for _attempt in 1..=3 {
        let selection = match &known.checkpoint {
            None => store.query(&Query::event_types([EMAIL_REGISTERED]))?,
            Some(checkpoint) => store.query_after(checkpoint)?,
        };
        records_read += selection.records.len();
        for record in selection.records {
            known.emails.insert(record.payload);
        }
        known.checkpoint = Some(selection.checkpoint);
        if known.emails.contains(email.as_bytes()) {
            return Ok((Registration::Taken, records_read));
        }
        match store.append(vec![registered(email)], Some(selection.token))? {
            Commit::Appended { .. } => return Ok((Registration::Registered, records_read)),
            Commit::Conflict => continue,
        }
    }
    Ok((Registration::NotProcessed, records_read))
}

/// Prints one request: the address, the result, the number of records read and the time it took.
fn print_request(email: &str, answer: &(Registration, usize), started: Instant) {
    let milliseconds = started.elapsed().as_secs_f64() * 1000.0;
    let result = format!("{:?}", answer.0);
    let records_read = answer.1;
    println!(
        "  {email:<18} {result:<12} records read: {records_read:>6}   time: {milliseconds:>6.2} ms"
    );
}

fn main() -> Result<(), StoreError> {
    let path = std::env::temp_dir().join(format!("unique-email-{}.redb", std::process::id()));
    let store = EventStore::open(&path)?;
    for batch in 0..ALREADY_REGISTERED / 10_000 {
        let first = batch * 10_000;
        let events = (first..first + 10_000)
            .map(|number| registered(&format!("user{number}@example.com")))
            .collect();
        store.append(events, None)?;
    }
    println!("{ALREADY_REGISTERED} email addresses are registered.");

    println!("\nWay 1, full read: every request reads all registered addresses.");
    for email in ["ada@example.com", "ada@example.com", "bob@example.com"] {
        let started = Instant::now();
        let answer = register_with_full_read(&store, email)?;
        print_request(email, &answer, started);
    }

    println!("\nWay 2, kept addresses: only the first request reads all registered addresses.");
    let mut known = KnownEmails {
        emails: BTreeSet::new(),
        checkpoint: None,
    };
    for email in ["cleo@example.com", "cleo@example.com", "dan@example.com"] {
        let started = Instant::now();
        let answer = register_with_kept_emails(&store, &mut known, email)?;
        print_request(email, &answer, started);
    }

    println!(
        "\nThe condition: an append is refused when an address was registered after the read."
    );
    // A request reads all registered addresses and gets a token.
    let selection = store.query(&Query::event_types([EMAIL_REGISTERED]))?;
    // Before it appends, another request registers the same address.
    store.append(vec![registered("eve@example.com")], None)?;
    // The append with the token of the earlier read is refused, and nothing is stored.
    let commit = store.append(vec![registered("eve@example.com")], Some(selection.token))?;
    println!("  {:<18} {commit:?}", "eve@example.com");
    // The next request reads the 2 records that are new for way 2 and finds the address.
    let started = Instant::now();
    let answer = register_with_kept_emails(&store, &mut known, "eve@example.com")?;
    print_request("eve@example.com", &answer, started);

    drop(store);
    if std::fs::remove_file(&path).is_err() {
        println!("The storage file {} was not removed.", path.display());
    }
    Ok(())
}
