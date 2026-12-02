//! Keeps personal data out of the events, so that it can be erased.
//!
//! The name and the email address of a customer are a row in an encrypted DuckDB table. An
//! event holds only the number of the customer. An erasure deletes the row and no event.
//!
//! Run it from the root of the repository: `cargo run --release -p personal-data`

#![forbid(unsafe_code)]

use std::path::Path;
use std::process::ExitCode;

use actadb::{Commit, Event, EventReader, EventRecord, EventStore, Query};
use duckdb::{Connection, OptionalExt};

const CUSTOMER_REGISTERED: &str = "CustomerRegistered";
const CUSTOMER_ERASED: &str = "CustomerErased";
const ORDER_PLACED: &str = "OrderPlaced";
const KEY: &str = "the key of this example"; // An application takes it from its configuration.
// A sequence gives the numbers, so the number of a deleted row is never given again.
const CREATE: &str = "CREATE SEQUENCE numbers; CREATE TABLE customers \
    (number BIGINT PRIMARY KEY DEFAULT nextval('numbers'), name VARCHAR, email VARCHAR);";
const INSERT: &str = "INSERT INTO customers (name, email) VALUES (?1, ?2) RETURNING number";
const SELECT: &str = "SELECT name || ' <' || email || '>' FROM customers WHERE number = ?1";
const DELETE: &str = "DELETE FROM customers WHERE number = ?1";
const COUNT: &str = "SELECT count(*) FROM customers WHERE number = ?1";
const PEOPLE: [(&str, &str); 2] = [
    ("Ada Moore", "ada@example.com"),
    ("Bob Stone", "bob@example.com"),
];

/// A failure of the event store, of the table or of a file, as its message.
struct Failure(String);
impl<E: std::error::Error> From<E> for Failure {
    fn from(error: E) -> Self {
        Self(error.to_string())
    }
}

#[derive(Debug)]
enum Answer {
    Placed,
    Erased,
    CustomerUnknown,
    CustomerErased,
    NotProcessed,
}

fn event(event_type: &str, payload: String) -> Event {
    Event {
        event_type: event_type.to_owned(),
        payload: payload.into_bytes(),
    }
}

/// Says whether the records hold an event of this type with exactly this payload.
fn holds(records: &[EventRecord], kind: &str, payload: &str) -> bool {
    let mut of_kind = records.iter().filter(|record| record.event_type == kind);
    of_kind.any(|record| record.payload == payload.as_bytes())
}

/// Stores the personal data as a row and appends an event with the number of the row.
/// The event holds no name and no email address.
fn register(store: &EventStore, table: &Connection, person: (&str, &str)) -> Result<i64, Failure> {
    let customer: i64 = table.query_row(INSERT, [person.0, person.1], |row| row.get(0))?;
    let registered = event(CUSTOMER_REGISTERED, format!("customer {customer}"));
    if let Err(error) = store.append(vec![registered], None) {
        table.execute(DELETE, [customer])?;
        return Err(error.into());
    }
    Ok(customer)
}

/// Places an order for a customer who is registered and not erased. It reads only events.
fn place_order(store: &EventStore, customer: i64, item: &str) -> Result<Answer, Failure> {
    let query = Query::event_types([CUSTOMER_REGISTERED, CUSTOMER_ERASED]);
    let who = format!("customer {customer}");
    for _attempt in 1..=3 {
        let selection = store.query(&query)?;
        if !holds(&selection.records, CUSTOMER_REGISTERED, &who) {
            return Ok(Answer::CustomerUnknown);
        }
        if holds(&selection.records, CUSTOMER_ERASED, &who) {
            return Ok(Answer::CustomerErased);
        }
        let placed = event(ORDER_PLACED, format!("{who}: {item}"));
        match store.append(vec![placed], Some(selection.token))? {
            Commit::Appended { .. } => return Ok(Answer::Placed),
            Commit::Conflict => continue,
        }
    }
    Ok(Answer::NotProcessed)
}

/// Deletes the row of the customer and appends an event that says so.
/// The row is deleted first, so the personal data is gone even if the append does not happen.
fn erase(store: &EventStore, table: &Connection, customer: i64) -> Result<Answer, Failure> {
    let query = Query::event_types([CUSTOMER_REGISTERED, CUSTOMER_ERASED]);
    let who = format!("customer {customer}");
    for _attempt in 1..=3 {
        let selection = store.query(&query)?;
        if !holds(&selection.records, CUSTOMER_REGISTERED, &who) {
            return Ok(Answer::CustomerUnknown);
        }
        table.execute(DELETE, [customer])?;
        if holds(&selection.records, CUSTOMER_ERASED, &who) {
            return Ok(Answer::CustomerErased);
        }
        let erased = event(CUSTOMER_ERASED, who.clone());
        match store.append(vec![erased], Some(selection.token))? {
            Commit::Appended { .. } => return Ok(Answer::Erased),
            Commit::Conflict => continue,
        }
    }
    Ok(Answer::NotProcessed)
}

/// Prints every order with the personal data of its customer, if the row still exists.
fn print_orders(store: &EventStore, table: &Connection) -> Result<(), Failure> {
    let orders = store.query(&Query::event_types([ORDER_PLACED]))?.records;
    for (index, record) in orders.iter().enumerate() {
        let payload = String::from_utf8_lossy(&record.payload);
        if let Some((who, item)) = payload.split_once(": ") {
            let number = who.trim_start_matches("customer ");
            let row = table.query_row(SELECT, [number], |row| row.get::<_, String>(0));
            let erased = || format!("{who}, personal data erased");
            let person = row.optional()?.unwrap_or_else(erased);
            println!("  order {}   {item:<14}   {person}", index + 1);
        }
    }
    Ok(())
}

/// Counts how often a text is in the bytes of a file.
fn found(path: &Path, text: &str) -> Result<usize, Failure> {
    let bytes = std::fs::read(path)?;
    let parts = bytes.windows(text.len());
    Ok(parts.filter(|part| *part == text.as_bytes()).count())
}

fn run(store_path: &Path, table_path: &Path) -> Result<(), Failure> {
    let store = EventStore::open(store_path)?;
    let table = Connection::open_in_memory()?;
    // DuckDB writes an encrypted file only with the extension httpfs loaded.
    let path = table_path.display();
    let attach = format!("ATTACH '{path}' AS people (ENCRYPTION_KEY '{KEY}'); USE people;");
    table.execute_batch(&["INSTALL httpfs; LOAD httpfs;", &attach, CREATE].concat())?;
    println!("Register 2 customers. The table gets name and email, the event gets the number.");
    for (name, email) in PEOPLE {
        let customer = register(&store, &table, (name, email))?;
        println!("  customer {customer}   {name} <{email}>");
    }
    println!("\nPlace 3 orders. An order is an event with the number of the customer.");
    for (customer, item) in [(1, "coffee grinder"), (2, "desk lamp"), (1, "water kettle")] {
        let answer = place_order(&store, customer, item)?;
        println!("  customer {customer}   {item:<14}   {answer:?}");
    }
    println!("\nThe orders, with the personal data from the table.");
    print_orders(&store, &table)?;
    println!("\nErase customer 1. The row is deleted, and one event says that it happened.");
    println!("  customer 1   {:?}", erase(&store, &table, 1)?);
    println!("\nThe orders after the erasure. No order is lost.");
    print_orders(&store, &table)?;
    println!("\nAn order for the erased customer is refused.");
    let answer = place_order(&store, 1, "tea pot")?;
    println!("  customer 1   {:<14}   {answer:?}", "tea pot");
    println!("\nAll events in the store. No event holds a name or an email address.");
    for record in EventReader::open(store_path)?.records_after(0, 100)? {
        let (position, payload) = (record.position, String::from_utf8_lossy(&record.payload));
        println!("  {position}   {:<18}   {payload}", record.event_type);
    }
    let rows = [1, 2].map(|number| table.query_row(COUNT, [number], |row| row.get::<_, i64>(0)));
    drop((store, table));
    println!("\nWhat is left of the 2 customers.");
    let mut readable = 0;
    for ((name, mail), rows) in PEOPLE.into_iter().zip(rows) {
        let (rows, hits) = (rows?, found(store_path, name)? + found(store_path, mail)?);
        readable += found(table_path, name)? + found(table_path, mail)?;
        println!("  {name}, {mail}   rows in the table: {rows}   found in the event store: {hits}");
    }
    print!("\nThe file of the table is encrypted. ");
    println!("Names and email addresses readable in its bytes: {readable}");
    Ok(())
}

fn main() -> ExitCode {
    let base = std::env::temp_dir().join(format!("personal-data-{}", std::process::id()));
    let paths = [base.with_extension("redb"), base.with_extension("duckdb")];
    let result = run(&paths[0], &paths[1]);
    for path in &paths {
        if path.exists() && std::fs::remove_file(path).is_err() {
            println!("The file {} was not removed.", path.display());
        }
    }
    let Err(Failure(message)) = result else {
        return ExitCode::SUCCESS;
    };
    eprintln!("personal-data failed: {message}");
    ExitCode::FAILURE
}
