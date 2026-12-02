# Example: personal data that can be erased

ActaDB never changes or removes a stored event. A person can still ask that their personal data is erased. This example shows a simple way to have both: the personal data is not in the events. It is a row in a table, and an event holds only the number of this row. An erasure deletes the row, and the events stay as they are.

The table is in an encrypted DuckDB file beside the storage file of ActaDB. The example is about the principle and not about DuckDB: another database with a table can take its place. The whole program is one file: [`src/main.rs`](src/main.rs).

## Run

Run it from the root of the repository:

```sh
cargo run --release -p personal-data
```

Nothing has to be installed before. The first build downloads the DuckDB library in version 2.0.1. The first run downloads the DuckDB extension `httpfs`, because DuckDB writes an encrypted file only with this extension. DuckDB keeps it in the folder `.duckdb` of the home folder. Both downloads need a connection to the internet.

The program creates its 2 files in the temporary folder of the system and removes them at the end.

## Output

Every run prints this:

```text
Register 2 customers. The table gets name and email, the event gets the number.
  customer 1   Ada Moore <ada@example.com>
  customer 2   Bob Stone <bob@example.com>

Place 3 orders. An order is an event with the number of the customer.
  customer 1   coffee grinder   Placed
  customer 2   desk lamp        Placed
  customer 1   water kettle     Placed

The orders, with the personal data from the table.
  order 1   coffee grinder   Ada Moore <ada@example.com>
  order 2   desk lamp        Bob Stone <bob@example.com>
  order 3   water kettle     Ada Moore <ada@example.com>

Erase customer 1. The row is deleted, and one event says that it happened.
  customer 1   Erased

The orders after the erasure. No order is lost.
  order 1   coffee grinder   customer 1, personal data erased
  order 2   desk lamp        Bob Stone <bob@example.com>
  order 3   water kettle     customer 1, personal data erased

An order for the erased customer is refused.
  customer 1   tea pot          CustomerErased

All events in the store. No event holds a name or an email address.
  1   CustomerRegistered   customer 1
  2   CustomerRegistered   customer 2
  3   OrderPlaced          customer 1: coffee grinder
  4   OrderPlaced          customer 2: desk lamp
  5   OrderPlaced          customer 1: water kettle
  6   CustomerErased       customer 1

What is left of the 2 customers.
  Ada Moore, ada@example.com   rows in the table: 0   found in the event store: 0
  Bob Stone, bob@example.com   rows in the table: 1   found in the event store: 0

The file of the table is encrypted. Names and email addresses readable in its bytes: 0
```

## How to read the output

- **Register.** The name and the email address of a customer are stored as a row in the table, and the table gives the row a number. The event `CustomerRegistered` holds only this number.
- **Place an order.** The event `OrderPlaced` holds the number of the customer and the item. Before the program appends it, it reads the `CustomerRegistered` and `CustomerErased` events and checks that the customer is registered and not erased. It does not need the table for this. It appends with the token of this read. When the customer was erased in between, the store refuses the append, and the program reads again and refuses the order.
- **The orders.** The list is built from the `OrderPlaced` events. For every order the program looks up the row of the customer. This is the only place where the events and the personal data come together.
- **Erase.** The program deletes the row and appends the event `CustomerErased`. This event holds the number of the customer and nothing else.
- **After the erasure.** All 3 orders are still in the list. The row of customer 1 is gone, and the list says so. A new order for customer 1 is refused, because the store holds the event `CustomerErased` for this customer.
- **All events.** The store holds 6 events. No event was changed or removed for the erasure, and no event holds a name or an email address.
- **What is left.** For both customers the program counts the rows in the table with a query, and it searches the bytes of the storage file of ActaDB for the name and the email address. Ada Moore has no row any more, and Bob Stone still has his. The storage file holds neither of them, because no event ever held them.
- **The file of the table.** The program also searches the bytes of the DuckDB file for the names and the email addresses of both customers. It finds none, also not those of Bob Stone, whose row still exists, because this file is encrypted.

## What the program takes care of

- **The order of the 2 writes.** A registration stores the row first and appends the event after it. If the append fails, the program deletes the row again. An erasure deletes the row first and appends the event after it. If the program stops in between, the personal data is already gone, and the next erasure of this customer appends the event.
- **The table is encrypted.** The DuckDB file is attached with a key, and without this key the file cannot be read. In the example the key is a constant in the program. An application takes it from its configuration.
- **A number is given only once.** The numbers come from a sequence. The number of an erased customer is never given to another customer, so the orders of the erased customer never belong to someone else.

## A note on deleted rows

After the erasure no query returns the row. DuckDB still keeps the bytes of a deleted row in its file, encrypted like everything else in it, until the database is copied into a new file with `COPY FROM DATABASE`. Not every application needs this step. An application that also has to remove these bytes copies the database after an erasure, or at regular times.

## What the example leaves out

- A copy of the table outside the program, such as a backup, holds the row until the copy is replaced.
- A text that a person types, such as a note on an order, can hold personal data. Such a text belongs in the table and not in an event.
