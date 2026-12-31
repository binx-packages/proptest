#!/bin/sh
# The same work with this package, Go and Rust: three runs each, taking turns, the
# best of each kept. Needs Go, Rust and python3. BINX=another-binx ./run.sh builds
# with another compiler.
set -eu
cd "$(dirname "$0")"

binx=${BINX:-binx}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

$binx build speed.bx -o "$dir/speed" >/dev/null
$binx build --unchecked speed.bx -o "$dir/tuned" >/dev/null
(cd go && go build -o "$dir/go" .)
(cd rust && nice cargo build --release --quiet ${CARGO_FLAGS:-} --target-dir "${CARGO_TARGET_DIR:-$dir/target}")
rust=${CARGO_TARGET_DIR:-$dir/target}/release/proptestbench

uptime
for turn in 1 2 3; do
  nice "$dir/speed" >> "$dir/all.txt" 2>/dev/null
  nice "$dir/tuned" 2>/dev/null | sed 's/|proptest|/|proptest (tuned)|/' >> "$dir/all.txt"
  nice "$dir/go" >> "$dir/all.txt"
  nice "$rust" >> "$dir/all.txt" 2>/dev/null
done
uptime

python3 - "$dir/all.txt" <<'P'
import sys
best, right = {}, {}
for line in open(sys.argv[1]):
    what, who, time, count = line.strip().split("|")
    best[what, who] = min(float(time), best.get((what, who), 1e12))
    right[what, who] = count
names = list(dict.fromkeys(w for _, w in best))
print("| | " + " | ".join(names) + " |")
print("|---" * (len(names) + 1) + "|")
for what in dict.fromkeys(w for w, _ in best):
    cells = []
    for n in names:
        if (what, n) not in best:
            cells.append("-")
            continue
        found = f" ({right[what, n]} of 20)" if "a mistake" in what else ""
        cells.append(f"{best[what, n]:,.0f}{found}")
    print(f"| {what} | " + " | ".join(cells) + " |")
P
