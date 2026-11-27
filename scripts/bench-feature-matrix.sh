#!/usr/bin/env bash

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
CRATE_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
cd "${CRATE_DIR}/.."
RESULTS_DIR="${CRATE_DIR}/benches/results"
mkdir -p "${RESULTS_DIR}"

BENCH_ARGS=()
if (($# > 0)); then
  BENCH_ARGS=("$@")
elif [[ -n "${CRITERION_ARGS:-}" ]]; then
  read -r -a BENCH_ARGS <<< "${CRITERION_ARGS}"
fi

combo_slug() {
  local label="$1"
  label="${label//,/__}"
  label="${label// /_}"
  printf '%s' "${label}"
}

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

for ((mask = 0; mask < (1 << ${#PERF_FEATURES[@]}); mask++)); do
  perf_csv="$(feature_set_for_mask "${mask}")"

  if [[ -n "${perf_csv}" ]]; then
    std_csv="std,${perf_csv}"
    no_std_label="${perf_csv}"
  else
    std_csv="std"
    no_std_label="no-default-features"
  fi

  echo
  echo "==> Criterion bench: ${std_csv}"
  std_slug="$(combo_slug "${std_csv}")"
  std_dir="${RESULTS_DIR}/${std_slug}"
  mkdir -p "${std_dir}"
  {
    printf 'kind=criterion\n'
    printf 'features=%s\n' "${std_csv}"
  } > "${std_dir}/metadata.txt"
  if ((${#BENCH_ARGS[@]} > 0)); then
    CARGO_TARGET_DIR="${std_dir}/target" \
      cargo bench -p rs-html --bench feature_matrix --no-default-features --features "${std_csv}" \
      -- "${BENCH_ARGS[@]}" | tee "${std_dir}/criterion.log"
  else
    CARGO_TARGET_DIR="${std_dir}/target" \
      cargo bench -p rs-html --bench feature_matrix --no-default-features --features "${std_csv}" \
      | tee "${std_dir}/criterion.log"
  fi

  echo "==> no_std compile check: ${no_std_label}"
  no_std_slug="$(combo_slug "${no_std_label}")"
  no_std_dir="${RESULTS_DIR}/no-std__${no_std_slug}"
  mkdir -p "${no_std_dir}"
  {
    printf 'kind=no-std-check\n'
    printf 'features=%s\n' "${no_std_label}"
  } > "${no_std_dir}/metadata.txt"
  if [[ -n "${perf_csv}" ]]; then
    CARGO_TARGET_DIR="${no_std_dir}/target" \
      cargo check -p rs-html --no-default-features --features "${perf_csv}" \
      | tee "${no_std_dir}/check.log"
  else
    CARGO_TARGET_DIR="${no_std_dir}/target" \
      cargo check -p rs-html --no-default-features \
      | tee "${no_std_dir}/check.log"
  fi
done
