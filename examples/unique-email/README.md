# Example: every email address only once

This example registers email addresses in an ActaDB store. An address can be registered only once. The program does this in 2 ways and prints for every request how many records it read and how long it took.

The whole program is one file: [`src/main.rs`](src/main.rs).

## Run

Run it from the root of the repository:

```sh
cargo run --release -p unique-email
```

The program creates its storage file in the temporary folder of the system and removes it at the end.

## The 2 ways

Both ways store one `EmailRegistered` event for every address. The payload of the event is the address. Both ways append with the token of their read, so the store refuses the append when an address was registered in between.

**Way 1, full read.** Every request reads all `EmailRegistered` records and checks whether the address is among them. This is the simplest way. A request gets slower as the store grows, because it reads all records every time.

**Way 2, kept addresses.** The program keeps the addresses it has read, together with the checkpoint of its last read. Only the first request reads all records. Every later request reads only the records that were stored after the checkpoint and adds their addresses to the kept ones. How long a later request takes does not depend on the size of the store.

## Output

Before the first request the program stores 100,000 registered addresses. This is the output of one run. The times differ from machine to machine.

```text
100000 email addresses are registered.

Way 1, full read: every request reads all registered addresses.
  ada@example.com    Registered   records read: 100000   time:  44.39 ms
  ada@example.com    Taken        records read: 100001   time:  36.70 ms
  bob@example.com    Registered   records read: 100001   time:  46.49 ms

Way 2, kept addresses: only the first request reads all registered addresses.
  cleo@example.com   Registered   records read: 100002   time:  52.18 ms
  cleo@example.com   Taken        records read:      1   time:   0.01 ms
  dan@example.com    Registered   records read:      0   time:   6.13 ms

The condition: an append is refused when an address was registered after the read.
  eve@example.com    Conflict
  eve@example.com    Taken        records read:      2   time:   0.01 ms
```

## How to read the output

- In way 1 every request reads all records, also the request that finds the address taken.
- In way 2 only the first request reads all records. The second request reads 1 record, the registration of `cleo@example.com` that the first request appended itself. The third request reads no record, because nothing was stored since the read before.
- A request that registers an address appends 1 event, and its time includes this append. A request that finds the address taken appends nothing.
- The last part shows the condition. A request reads, then `eve@example.com` is registered by another request, then the first request appends with the token of its read. The store answers `Conflict` and stores nothing. The request after that reads the 2 records that are new for way 2, `dan@example.com` and `eve@example.com`, and answers `Taken`.

## Limits of way 2

- The kept addresses are in the memory of the program. After a restart the first request reads all records again.
- The kept addresses and the checkpoint always change together. A program with several threads puts both behind one lock.
