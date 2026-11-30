#!/usr/bin/env bash
# Starts the seat booking example in one tmux window with 4 panes:
# the stream of events at the top and 3 desks below it.
# It needs tmux. Run it from the root of the repository: examples/seat-booking/run.sh

set -euo pipefail

if ! command -v tmux >/dev/null; then
    echo "This example needs tmux. Install it, for example with: brew install tmux" >&2
    exit 1
fi
if [ -n "${TMUX:-}" ]; then
    echo "This example opens its own tmux window. Run the script outside of tmux." >&2
    exit 1
fi

columns="$(tput cols)"
lines="$(tput lines)"
if [ "$columns" -lt 80 ] || [ "$lines" -lt 20 ]; then
    echo "The terminal window is too small. The example needs at least 80 columns and 20 lines." >&2
    exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"
cargo build --release --locked -p seat-booking -p actadb-inspect

programs="${CARGO_TARGET_DIR:-$root/target}/release"
directory="$(mktemp -d)"
store="$directory/seats.redb"

# The example runs on its own tmux server, so the settings and sessions of the user stay untouched.
seats() {
    tmux -S "$directory/tmux" -f /dev/null "$@"
}

remove_example() {
    seats kill-server 2>/dev/null || true
    rm -rf "$directory"
}
trap remove_example EXIT

# A desk without input creates the storage file and ends. The stream needs the file to exist.
"$programs/seat-booking" "$store" setup </dev/null >/dev/null

seats new-session -d -s seats -x "$columns" -y "$lines" "$programs/actadb-inspect" "$store" --follow
seats set-window-option -g main-pane-height "$((lines / 3))"
seats set-window-option -g pane-border-status top
seats set-window-option -g pane-border-format ' #{pane_title} '
seats set-window-option -g window-status-current-format ''
seats set-option -g mouse on
seats set-option -g status-left ' Typing at: #{?pane_synchronized,all desks,one desk} '
seats set-option -g status-left-length 30
seats set-option -g status-right ' Ctrl-b arrow: move | Ctrl-b a: all desks | quit: end '
seats set-option -g status-right-length 60
# Ctrl-b a sends every key to all 3 desks at once, and back to one desk. The stream takes no input.
seats bind-key a set-window-option synchronize-panes
seats select-pane -t seats -T 'stream of events: actadb-inspect --follow'
seats select-pane -t seats -d

# When a desk ends, the whole example ends.
for number in 1 2 3; do
    seats split-window -t seats sh -c '"$1" "$2" "$3"; tmux kill-server' sh \
        "$programs/seat-booking" "$store" "desk $number"
    seats select-pane -t seats -T "desk $number"
    seats select-layout -t seats main-horizontal
done

seats select-pane -t seats:0.1
seats attach-session -t seats || true

echo "The seat booking example has ended. Its storage file is removed."
