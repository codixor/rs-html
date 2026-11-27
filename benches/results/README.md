# html benchmark summary

This checked-in Markdown file is the compact benchmark snapshot we keep in git.
The generated benchmark output is ignored, except for the two retained HTML reports:

- Baseline report: [std/target/criterion/report/index.html](std/target/criterion/report/index.html)
- Full perf report: [std__perf-memchr__perf-smallvec__perf-compact-str__perf-zerocopy/target/criterion/report/index.html](std__perf-memchr__perf-smallvec__perf-compact-str__perf-zerocopy/target/criterion/report/index.html)

## Benchmark flow

1. Quick full-matrix sweep:

```bash
bash scripts/bench-feature-matrix.sh --sample-size 10 --warm-up-time 0.02 --measurement-time 0.02
```

2. Slower finalist rerun:

```bash
CARGO_TARGET_DIR=html/benches/results/final/std cargo bench -p html --bench feature_matrix --no-default-features --features std -- --sample-size 30 --warm-up-time 0.1 --measurement-time 0.1
CARGO_TARGET_DIR=html/benches/results/final/std__perf-memchr__perf-compact-str cargo bench -p html --bench feature_matrix --no-default-features --features std,perf-memchr,perf-compact-str -- --sample-size 30 --warm-up-time 0.1 --measurement-time 0.1
CARGO_TARGET_DIR=html/benches/results/final/std__perf-memchr__perf-smallvec__perf-compact-str__perf-zerocopy cargo bench -p html --bench feature_matrix --no-default-features --features std,perf-memchr,perf-smallvec,perf-compact-str,perf-zerocopy -- --sample-size 30 --warm-up-time 0.1 --measurement-time 0.1
```

The quick matrix was useful for narrowing the field, but the slower finalist rerun is the one to trust more.

## Final recommendation

The best overall default perf combination is:

- `perf-memchr`
- `perf-compact-str`

On the slower finalist rerun, `std + perf-memchr + perf-compact-str` had the best geometric-mean time ratio versus baseline `std`.

| Finalist combo | Geometric mean vs `std` | Benchmark wins |
| --- | ---: | ---: |
| `std + perf-memchr + perf-compact-str` | `0.7722x` | `17 / 48` |
| `std + perf-memchr + perf-smallvec + perf-compact-str + perf-zerocopy` | `0.8673x` | `7 / 48` |
| `std` | `1.0000x` | `24 / 48` |

## Representative results

| Benchmark | `std` | `std + memchr + compact_str` | `std + memchr + smallvec + compact_str + zerocopy` |
| --- | ---: | ---: | ---: |
| `encode_text/cow/plain` | `102.866 ns` | `13.101 ns` | `11.319 ns` |
| `encode_text/vec/plain` | `280.789 ns` | `23.879 ns` | `20.419 ns` |
| `encode_text/writer/sparse` | `123.891 ns` | `57.738 ns` | `59.740 ns` |
| `encode_quoted_attribute/writer/plain` | `320.835 ns` | `28.317 ns` | `27.234 ns` |
| `decode_html_entities/vec/plain` | `59.069 ns` | `19.590 ns` | `23.915 ns` |
| `decode_html_entities/writer/dense` | `1041.568 ns` | `1258.016 ns` | `1106.432 ns` |
| `decode_html_entities_in_attribute/writer/decoded` | `154.411 ns` | `145.942 ns` | `197.327 ns` |

## Interpretation

- The full stack wins a few raw encode-path microbenchmarks, especially the plain encode cases.
- `perf-smallvec` and `perf-zerocopy` do not pay for themselves consistently enough to beat `memchr + compact_str` overall.
- Dense decode remains a caution area: the baseline still wins some of those cases.
- `decode_html_entities_in_attribute/writer/decoded` improves with `memchr + compact_str` but regresses with the full stack.

## Local result paths

- Retained baseline HTML report: `std/target/criterion/report/index.html`
- Retained full perf HTML report: `std__perf-memchr__perf-smallvec__perf-compact-str__perf-zerocopy/target/criterion/report/index.html`
- Finalist rerun outputs: `final/std`, `final/std__perf-memchr__perf-compact-str`, `final/std__perf-memchr__perf-smallvec__perf-compact-str__perf-zerocopy`
