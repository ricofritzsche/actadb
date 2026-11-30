# Example: a warehouse app

This example is a warehouse app built on ActaDB. You receive goods, reserve them for an order, issue them, release a reservation and count stock. It has 5 commands and 2 queries behind an HTTP API, and events are the only thing it stores.

It shows 3 things:

- how an application is built from capabilities, with one folder for every command and every query
- how a command reads events, computes its result and appends its events with the condition that what it read still holds
- how a capability keeps what it built from the events, so that a request reads only the events that are new

## Run

Run it from the root of the repository. Both settings are required:

```sh
PORT=8080 EVENT_STORE_PATH=/tmp/warehouse.redb cargo run --release -p warehouse-http
```

The program prints `warehouse_listening address=0.0.0.0:8080` when it is ready, and Ctrl+C stops it. It creates the storage file when the file does not exist. The next start continues with the events that are stored.

## A first round

These requests receive 5 pieces of the item `A-1`, reserve 3 of them, issue the reservation and count the stock. Each request is followed by its answer.

```sh
curl -X POST localhost:8080/goods-receipts -H 'content-type: application/json' \
  -d '{"sku":"A-1","quantity":5,"reference":"PO-1"}'
```

```json
{"result":"received"}
```

```sh
curl -X POST localhost:8080/stock-reservations -H 'content-type: application/json' \
  -d '{"sku":"A-1","quantity":3,"order_ref":"SO-1"}'
```

```json
{"result":"reserved","reservation_id":"0641c2b0-f577-4793-96f1-981cac0ca647"}
```

The reservation id is created by the application, so yours is another one. Use it in the request that issues the goods.

A second reservation of 3 pieces is rejected, because only 2 are available:

```sh
curl -X POST localhost:8080/stock-reservations -H 'content-type: application/json' \
  -d '{"sku":"A-1","quantity":3,"order_ref":"SO-2"}'
```

```json
{"result":"rejected","reason":"insufficient_stock"}
```

```sh
curl localhost:8080/stock-levels
```

```json
{"items":[{"sku":"A-1","on_hand":5,"reserved":3,"available":2}]}
```

```sh
curl -X POST localhost:8080/goods-issues -H 'content-type: application/json' \
  -d '{"reservation_id":"0641c2b0-f577-4793-96f1-981cac0ca647"}'
```

```json
{"result":"issued"}
```

A count finds 1 piece instead of 2. The counted quantity is what was found, not the difference:

```sh
curl -X POST localhost:8080/stock-adjustments -H 'content-type: application/json' \
  -d '{"sku":"A-1","counted_quantity":1,"reason":"damage"}'
```

```json
{"result":"adjusted"}
```

```sh
curl 'localhost:8080/stock-ledger?sku=A-1'
```

```json
{"sku":"A-1","movements":[{"occurred_at":1795946009719,"kind":"receipt","change":5,"balance":5},{"occurred_at":1795946009729,"kind":"issue","change":-3,"balance":2},{"occurred_at":1795946009735,"kind":"adjustment","change":-1,"balance":1}]}
```

`occurred_at` is the time of the request in milliseconds, so your values differ.

## The API

| Request | Capability | Input | Answers |
|---|---|---|---|
| `POST /goods-receipts` | Receive Goods | `sku`, `quantity`, `reference` | `201` `received` |
| `POST /stock-reservations` | Reserve Stock | `sku`, `quantity`, `order_ref` | `201` `reserved` with the `reservation_id`. `409` `rejected` with the reason `insufficient_stock`. `503` `not_processed` |
| `POST /goods-issues` | Issue Goods | `reservation_id` | `201` `issued`. `409` `rejected` with the reason `reservation_not_found`, `already_issued`, `already_released` or `insufficient_stock`. `503` `not_processed` |
| `POST /reservation-releases` | Release Reservation | `reservation_id` | `201` `released`. `409` `rejected` with the reason `reservation_not_found`, `already_issued` or `already_released`. `503` `not_processed` |
| `POST /stock-adjustments` | Adjust Stock | `sku`, `counted_quantity`, `reason`, which is `damage`, `theft` or `count_error` | `201` `adjusted`. `503` `not_processed` |
| `GET /stock-levels` | Stock Overview | None | `200` with `on_hand`, `reserved` and `available` for every item |
| `GET /stock-ledger?sku=A-1` | Stock Ledger | `sku` | `200` with the movements of the item and the balance after each movement |

A rejection is a normal answer: a rule of the capability said no, and nothing was stored. `not_processed` means that every attempt of the command ended in a conflict. The section "How a command runs" says when that happens.

## The events

| Event | Written by | Fields |
|---|---|---|
| `GoodsReceived` | Receive Goods | `sku`, `quantity`, `reference`, `occurred_at` |
| `StockReserved` | Reserve Stock | `reservation_id`, `sku`, `quantity`, `order_ref`, `occurred_at` |
| `GoodsIssued` | Issue Goods | `reservation_id`, `sku`, `quantity`, `occurred_at` |
| `ReservationReleased` | Release Reservation | `reservation_id`, `sku`, `quantity`, `occurred_at` |
| `StockAdjusted` | Adjust Stock | `sku`, `counted_quantity`, `difference`, `reason`, `occurred_at` |

The payload of an event is a MessagePack map with field names. The store does not read it. Every capability declares the event it writes and the events it reads in its own file `events.rs`, and a reading capability declares only the fields it uses. There is no shared module for events.

`actadb-inspect` lists the stored events, also while the application runs. With `--follow` at the end of the command it stays open and prints every event that the application stores:

```sh
cargo run --release -p actadb-inspect -- /tmp/warehouse.redb
```

After the first round it prints 4 lines, each with the position, the time of recording, the event type and the payload:

```text
1	1795946009719	GoodsReceived	{"sku":"A-1","quantity":5,"reference":"PO-1","occurred_at":1795946009719}
2	1795946009723	StockReserved	{"reservation_id":"0641c2b0-f577-4793-96f1-981cac0ca647","sku":"A-1","quantity":3,"order_ref":"SO-1","occurred_at":1795946009723}
3	1795946009729	GoodsIssued	{"reservation_id":"0641c2b0-f577-4793-96f1-981cac0ca647","sku":"A-1","quantity":3,"occurred_at":1795946009729}
4	1795946009735	StockAdjusted	{"sku":"A-1","counted_quantity":1,"difference":-1,"reason":"damage","occurred_at":1795946009735}
```

The rejected reservation is not in the list, because a rejection stores nothing.

## How it is built

The example has 3 crates under [`crates/`](crates):

| Crate | Content |
|---|---|
| [`warehouse`](crates/warehouse) | The capabilities, and the type `Warehouse` that owns the event store, the providers and what the capabilities keep between requests |
| [`warehouse-http`](crates/warehouse-http) | The HTTP delivery, with one folder for every route: the request, the handler and the response |
| [`providers`](crates/providers) | The clock and the identifier source, for the application and for tests |

The delivery translates. It builds a command or a query from the request, calls the entry point of the capability and maps the result to a status code and a body. It holds no rule and it has no access to the store, because the fields of `Warehouse` are visible only inside the crate `warehouse`.

One capability is one folder under [`crates/warehouse/src/capabilities/`](crates/warehouse/src/capabilities). A capability imports no other capability. This is the folder of Reserve Stock:

```text
reserve_stock/
  command.rs                      ReserveStock, the command
  events.rs                       the event it writes and the events it reads
  context.rs                      the query, and the context of one request: the available quantity
  kept_context.rs                 what the capability keeps between requests
  reserve_stock.rs                the calculation, without I/O
  stock_reservation.rs            StockReservation, the result
  stock_reservation_rejection.rs  the reason of a rejection
  reservation_id.rs               ReservationId
  reserve_stock_error.rs          the technical failures
  process.rs                      process_reserve_stock, the entry point and the only file with I/O
  tests_*.rs                      the tests
```

## How a command runs

`process_reserve_stock` in [`process.rs`](crates/warehouse/src/capabilities/reserve_stock/process.rs) is the whole path of a reservation:

1. It takes the lock of its kept context.
2. It reads. The first request reads all events of the 4 types it needs with `query`. Every later request reads only the events after its checkpoint with `query_after`.
3. It adds the records it read to the kept context and keeps the checkpoint of this read.
4. It takes the context of the item from the kept context: the available quantity.
5. It reads the clock and runs the calculation in `reserve_stock.rs`. The calculation returns the result and the events.
6. A rejection returns here. Nothing is appended.
7. It appends the event with the token of its read. If the store answers `Appended`, the result is returned.
8. If the store answers `Conflict`, an event of one of the 4 types was stored after the read. The command continues at step 2, reads what is new and computes again. After 3 attempts it returns `NotProcessed`.

The other commands follow the same path. Receive Goods is shorter: it reads nothing, so it appends without a condition.

## What a capability keeps

A capability that reads keeps what it built from the events, together with the checkpoint of its last read.

| Capability | It keeps |
|---|---|
| Reserve Stock | The available quantity of every item |
| Issue Goods | Every reservation with its item and quantity, which reservations are issued or released, and the stock on hand of every item |
| Release Reservation | Every reservation with its item and quantity, and which reservations are issued or released |
| Adjust Stock | The stock on hand of every item |
| Stock Overview | The quantity on hand and the reserved quantity of every item |

- Every kept context starts empty. The first request of a capability reads all its events, and every later request reads only what is new. How long a later request takes does not depend on the number of stored events.
- Every capability has its own lock, and a command holds it from the read to the append. Two requests of the same capability run one after the other, so they cannot conflict with each other.
- Requests of different capabilities can conflict. Reserve Stock reads `GoodsReceived`, so a receipt that is stored between the read and the append of a reservation makes the store refuse the append. The reservation then reads the receipt and computes again.
- The kept contexts are in the memory of the program. They grow with the number of items and reservations, not with the number of events. After a restart the first request of each capability reads all its events again.
- Stock Ledger keeps nothing. Its answer is the list of the movements of one item, so it reads all movement events for every request, and a request takes longer as the store grows.

## Tests

```sh
cargo test -p providers -p warehouse -p warehouse-http
```

| File | What it tests |
|---|---|
| `tests_calculation.rs` | The calculation on cases that are written by hand |
| `tests_context.rs`, `tests_kept_context.rs` | What a command builds from records, in one read and in 2 reads. A query has `tests_projection.rs` and `tests_kept_projection.rs` for this |
| `tests_process.rs` | The entry point against a store in a temporary folder |
| `tests_conflict.rs` | 2 commands of the capability at the same time, and a record that is stored from outside between the read and the append of a command |
| `tests_token.rs` | One test for every event type of the query: a record of this type after the read makes the token invalid |
| `warehouse-http/src/tests_*.rs` | Every route through the router, without a network |

The conflict tests use the clock to stop a command between its read and its append. `PausingClock` holds the command when it reads the time. The test stores a record and then lets the command continue.

## Limits

- Several instances of the application can work on the same storage file. This is tested on one machine, not with a file on shared storage. Every instance keeps its own context, so commands of 2 instances can conflict and are then computed again.
- A query names event types, so the condition of an append is wide: every new event of one of these types counts, also when it belongs to another item. The page [Insights](https://ricofritzsche.github.io/actadb/insights.html) of the website shows what this means under load.
