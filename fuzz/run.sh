#!/usr/bin/env bash
# Run each target sequentially against its own fresh synthetic corpus.
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")" && pwd)
runs=${1:-1000}
run_dir=$(mktemp -d "$root/target/campaign.XXXXXXXX")
printf 'Campaign output: %s\n' "$run_dir"
export ASAN_OPTIONS=detect_leaks=1:quarantine_size_mb=64
for target in telex vni unicode mixed; do
    dir="$run_dir/$target"
    mkdir -p "$dir/seeds"
    printf '\x00\x00\x12\x95\x0e\x92\x97' > "$dir/seeds/controls"
    if [[ "$runs" -le 1000 ]]; then
        printf '\x00\xfePonta M4 long path' > "$dir/seeds/glyph-cap"
        printf '\x00\xffPonta M4 long path' > "$dir/seeds/raw-cap"
    fi
    printf '\x0a\xbc\x61\xcc\x81\xf0\x9f\x98\x80\xfd' > "$dir/seeds/unicode"
    printf '%s seed=5084932 runs=%s max_len=128\n' "$target" "$runs"
    /usr/bin/time -f 'wall_s=%e peak_rss_kib=%M exit=%x' \
        "$root/target/$target" "$dir/seeds" -seed=5084932 "-runs=$runs" -max_len=128 \
        -print_final_stats=1 "-artifact_prefix=$dir/" > "$dir/run.log" 2>&1 || {
        tail -n 40 "$dir/run.log" >&2
        exit 1
    }
    grep -E '^INFO: Loaded|^#[0-9]+[[:space:]]+DONE|^Done |^stat::|^wall_s=' "$dir/run.log"
    printf 'retained_input_files=%s\n' "$(find "$dir/seeds" -maxdepth 1 -type f -printf '\n' | wc -l)"
done
