#!/usr/bin/env bash
# CI guards: every tracked source file is at most 250 lines, both crate roots forbid unsafe
# code, and "unsafe" appears nowhere else in the crate sources.
set -euo pipefail
limit=250
offenders=0
fail() { echo "::error$1::$2"; offenders=$((offenders + 1)); }
while IFS= read -r file; do
  lines=$(wc -l < "$file" | tr -d '[:space:]')
  if [ "$lines" -gt "$limit" ]; then
    fail " file=${file}" "${file} has ${lines} lines (limit ${limit})"
  fi
done < <(git ls-files '*.rs' '*.py' '*.mjs' '*.sh' '*.yml' '*.md' ':!:CHANGELOG.md')
roots=(crates/scribal-core/src/lib.rs crates/scribal-py/src/lib.rs)
for root in "${roots[@]}"; do
  grep -q '^#!\[forbid(unsafe_code)\]$' "$root" || fail " file=${root}" "${root} lacks #![forbid(unsafe_code)]"
done
# The forbid lines are the only place the word may appear: no unsafe code, and no attribute
# that loosens the lint.
if git grep -n unsafe -- 'crates/*.rs' | grep -v -E '^crates/scribal-(core|py)/src/lib\.rs:[0-9]+:#!\[forbid\(unsafe_code\)\]$'; then
  fail "" "unsafe (code or lint attribute) appears in crate sources outside the forbid lines"
fi
bash scripts/check-pins.sh || offenders=$((offenders + 1))
[ "$offenders" -eq 0 ] || { echo "${offenders} guard failure(s)"; exit 1; }
echo "guards: all clear"
