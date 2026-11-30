# Example: every seat only once

This example books seats at 3 desks. Every desk is its own process, and all 3 write to the same ActaDB storage file. A seat is booked only once, also when 2 desks ask for it at the same moment. A fourth program shows every event at the moment it is stored.

The whole program of a desk is one file: [`src/main.rs`](src/main.rs).

## Run

> [!NOTE]
> The example needs [tmux](https://github.com/tmux/tmux/wiki/Installing). It shows the 4 programs in one terminal window.
>
> - macOS: `brew install tmux`
> - Debian or Ubuntu: `sudo apt install tmux`
> - Windows: tmux does not run on Windows itself. Install WSL with `wsl --install` in PowerShell, install tmux in the Linux of WSL with `sudo apt install tmux`, and run the example there.

Run the script from the root of the repository:

```sh
examples/seat-booking/run.sh
```

The script builds the example, creates a storage file in the temporary folder of the system and opens one window with 4 panes: the stream of events at the top and the 3 desks below it. The terminal window needs at least 80 columns and 20 lines.

## Book seats

Desk 1 has the cursor when the window opens.

1. Type `A1` and press Enter. Desk 1 answers `booked A1 at position 1`, and the stream shows the event.
2. Press `Ctrl-b` and then the right arrow key. The cursor is at desk 2. Type `A1` again. Desk 2 answers `taken A1 by desk 1`, and the stream shows nothing new.
3. Press `Ctrl-b` and then `a`. From now on every key goes to all 3 desks at once. Type `B2` and press Enter. One desk books the seat. The other 2 answer `conflict, reading again` and then `taken`.
4. Press `Ctrl-b` and then `a` again to type at one desk.
5. Type `quit` at a desk to end the example. The script stops the 4 programs and removes the storage file.

A seat is a name of letters and digits. `a1` and `A1` are the same seat.

This is the window of one run after these steps, with the seats `C3` and `D4` booked as well:

```text
── stream of events: actadb-inspect --follow ───────────────────────────────────────────────────────
phase=follow records=0 elapsed=0.0s
1       1796067617529   SeatBooked      text:A1 by desk 1
2       1796067621915   SeatBooked      text:B2 by desk 2
3       1796067622620   SeatBooked      text:C3 by desk 1
4       1796067628242   SeatBooked      text:D4 by desk 2

── desk 1 ──────────────────────┬── desk 2 ──────────────────────┬── desk 3 ────────────────────────
desk 1                          │desk 2                          │desk 3
Type a seat, press Enter.       │Type a seat, press Enter.       │Type a seat, press Enter.
Type quit to end.               │Type quit to end.               │Type quit to end.
> A1                            │> A1                            │> B2
  booked A1 at position 1       │  taken A1 by desk 1            │  conflict, reading again
> B2                            │> B2                            │  taken B2 by desk 2
  conflict, reading again       │  booked B2 at position 2       │> C3
  taken B2 by desk 2            │> C3                            │  conflict, reading again
> C3                            │  conflict, reading again       │  taken C3 by desk 1
  booked C3 at position 3       │  taken C3 by desk 1            │>
>                               │> D4                            │
                                │  booked D4 at position 4       │
                                │>                               │
 Typing at: one desk                           Ctrl-b arrow: move | Ctrl-b a: all desks | quit: end
```

## How a desk books a seat

A desk reads all `SeatBooked` events and checks whether the seat is among them. If it is, the desk answers `taken`. If it is not, the desk appends a `SeatBooked` event with the token of its read. The payload of the event is the seat and the desk, for example `A1 by desk 2`.

The token is the condition of the append. When another desk stored a `SeatBooked` event after the read, the store refuses the append and stores nothing. The desk prints `conflict, reading again`, reads the events again and answers with what it finds now. It tries this 3 times.

The condition covers all `SeatBooked` events. A booking of another seat between the read and the append also leads to a conflict. The desk then reads again and books its seat.

The 3 desks share only the storage file. No desk knows the others.

## The stream

The pane at the top runs [`actadb-inspect`](../../crates/actadb-inspect/README.md) with `--follow`. This is the tool of ActaDB that lists the records of a storage file and then prints every new record. A line has 4 values: the position of the event, the time it was recorded in milliseconds since 1 January 1970, the type of the event and its payload.
