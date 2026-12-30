#!/bin/sh
# Records the 100x30 catalog preview, asciiverse/lifecycler.cast
# (hub/RECORDING.md): the tank after five minutes of regular food, a feast, night
# and day. asciinema records a tmux pane (own socket, no status line, no user
# config). Needs asciinema 3 and tmux.
#   asciiverse/record-preview.sh target/release/lifecycler [out.cast]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=$(realpath -m "${2:-$here/lifecycler.cast}")
home=$(mktemp -d)
sock=avrec$$
trap 'tmux -L $sock kill-server 2>/dev/null || true; rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/lifecycler"
cd "$home"  # nothing in the recording names a local path
export HOME="$home" PATH="$home/bin:$PATH" USER=player LOGNAME=player \
  TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8 LIFECYCLER_NO_SOUND=1
key() { tmux -L "$sock" send-keys -t rec "$1"; }
tmux -L "$sock" -f /dev/null new-session -d -s rec -x 100 -y 30 lifecycler \
  \; set -g status off \; set -g escape-time 0 \; set -ga terminal-overrides ",*:Tc"
for _ in $(seq 120); do sleep 2.6; key f; done
(sleep 1
 for _ in 1 2 3 4 5 6; do key f; sleep 1; done
 sleep 7; key Space
 sleep 3; key f; sleep 1; key f; sleep 6; key Space
 sleep 2; key f; sleep 5
 tmux -L "$sock" kill-server) &
drive=$!
asciinema rec --headless --overwrite -q --window-size 100x30 --idle-time-limit 2 \
  --capture-env "TERM,COLORTERM,LANG" --title "Lifecycler" \
  --command "tmux -L $sock attach -t rec" "$home/raw.cast" || true
wait "$drive" || true
python3 -I "$here/castthin.py" "$home/raw.cast" "$out" 5
