#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

lean_output=$(lean +leanprover/lean4:v4.24.0 Realms.lean)
printf '%s\n' "$lean_output"
if [[ $lean_output == *sorryAx* ]]; then
  printf '%s\n' 'A Lean theorem depends on sorryAx.' >&2
  exit 1
fi

smt_output=$(z3 -smt2 publication.smt2)
printf '%s\n' "$smt_output"
mapfile -t statuses < <(printf '%s\n' "$smt_output" | awk '/^(sat|unsat|unknown)$/')
expected=(unsat unsat unsat unsat unsat sat unsat sat)
if [[ ${statuses[*]} != "${expected[*]}" ]]; then
  printf '%s\n' 'Unexpected Z3 results.' >&2
  exit 1
fi
