#!/usr/bin/env bash

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
CRATE_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
cd "${CRATE_DIR}/.."

PERF_FEATURES=(
  perf-memchr
  perf-smallvec
  perf-compact-str
  perf-zerocopy
)

join_csv() {
  local IFS=,
  printf '%s' "$*"
}

feature_set_for_mask() {
  local mask="$1"
  local selected=()

  for i in "${!PERF_FEATURES[@]}"; do
    if (( mask & (1 << i) )); then
      selected+=("${PERF_FEATURES[i]}")
    fi
  done

  if ((${#selected[@]} == 0)); then
    printf ''
  else
    join_csv "${selected[@]}"
  fi
}

run_clippy() {
  local label="$1"
  shift

  echo
  echo "==> cargo clippy ${label}"
  cargo clippy -q -p rs-html --message-format short --no-deps "$@" -- -D warnings
}

for ((mask = 0; mask < (1 << ${#PERF_FEATURES[@]}); mask++)); do
  perf_csv="$(feature_set_for_mask "${mask}")"

  if [[ -n "${perf_csv}" ]]; then
    run_clippy "no_std [${perf_csv}]" --lib --no-default-features --features "${perf_csv}"
    run_clippy "std [std,${perf_csv}]" --all-targets --no-default-features --features "std,${perf_csv}"
    run_clippy "rayon [std,rayon,${perf_csv}]" --all-targets --no-default-features --features "std,rayon,${perf_csv}"
  else
    run_clippy "no_std [no-default-features]" --lib --no-default-features
    run_clippy "std [std]" --all-targets --no-default-features --features "std"
    run_clippy "rayon [std,rayon]" --all-targets --no-default-features --features "std,rayon"
  fi
done
