#!/bin/sh
set -eu

cd "$(dirname "$0")"
lib_dir="$PWD/../target/debug"
test_dir=$(mktemp -d)
trap 'rm -rf "$test_dir"' EXIT

"${CC:-cc}" test_pretty_print.c -L "$lib_dir" -lbat_c -o "$test_dir/test_pretty_print"

export LD_LIBRARY_PATH="$lib_dir${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export DYLD_LIBRARY_PATH="$lib_dir${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
"$test_dir/test_pretty_print" > "$test_dir/output.txt"
cmp expected_output.txt "$test_dir/output.txt"
