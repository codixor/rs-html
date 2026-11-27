#[cfg(not(feature = "rayon"))]
compile_error!("rayon_batch bench requires the `rayon` feature");

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

#[derive(Clone, Copy)]
struct Sample {
    name: &'static str,
    text: &'static str,
}

const BATCH_SIZES: [usize; 4] = [1, 16, 256, 4096];

const ENCODE_SAMPLES: [Sample; 2] = [
    Sample {
        name: "plain",
        text: concat!(
            "The quick brown fox jumps over the lazy dog. ",
            "This line stays mostly ASCII and should avoid escaping work. ",
            "The quick brown fox jumps over the lazy dog. ",
            "This line stays mostly ASCII and should avoid escaping work."
        ),
    },
    Sample {
        name: "sparse",
        text: concat!(
            "a > b && a < c with \"quoted\" values and 'single quotes'. ",
            "Some paths stay plain, but a few HTML-sensitive bytes appear."
        ),
    },
];

const DECODE_SAMPLES: [Sample; 2] = [
    Sample {
        name: "sparse",
        text: "Hello&#x20;world&#x21; and a little &amp; more text with &#169; data.",
    },
    Sample {
        name: "dense",
        text: concat!(
            "&amp;&lt;&gt;&quot;&#x27;&#169;&#x20;",
            "&amp;&lt;&gt;&quot;&#x27;&#169;&#x20;",
            "&amp;&lt;&gt;&quot;&#x27;&#169;&#x20;"
        ),
    },
];

fn make_batch(sample: Sample, batch_size: usize) -> Vec<&'static str> {
    vec![sample.text; batch_size]
}

fn total_bytes(batch: &[&str]) -> u64 {
    batch.iter().map(|text| text.len() as u64).sum()
}

fn bench_encode_text_many(c: &mut Criterion) {
    let threads = rayon::current_num_threads();
    let mut group = c.benchmark_group(format!("rayon_encode_text_many_t{threads}"));

    for sample in ENCODE_SAMPLES {
        for batch_size in BATCH_SIZES {
            let batch = make_batch(sample, batch_size);
            group.throughput(Throughput::Bytes(total_bytes(&batch)));

            group.bench_with_input(
                BenchmarkId::new(format!("seq/{}", sample.name), batch_size),
                &batch,
                |b, batch| {
                    b.iter(|| {
                        black_box(
                            batch
                                .iter()
                                .map(|text| rs_html::encode_text(black_box(*text)).len())
                                .sum::<usize>(),
                        )
                    });
                },
            );

            group.bench_with_input(
                BenchmarkId::new(format!("rayon/{}", sample.name), batch_size),
                &batch,
                |b, batch| {
                    b.iter(|| {
                        black_box(
                            rs_html::encode_text_many(black_box(batch))
                                .iter()
                                .map(|text| text.len())
                                .sum::<usize>(),
                        )
                    });
                },
            );
        }
    }

    group.finish();
}

fn bench_encode_quoted_attribute_many(c: &mut Criterion) {
    let threads = rayon::current_num_threads();
    let mut group = c.benchmark_group(format!("rayon_encode_quoted_attribute_many_t{threads}"));

    for sample in ENCODE_SAMPLES {
        for batch_size in BATCH_SIZES {
            let batch = make_batch(sample, batch_size);
            group.throughput(Throughput::Bytes(total_bytes(&batch)));

            group.bench_with_input(
                BenchmarkId::new(format!("seq/{}", sample.name), batch_size),
                &batch,
                |b, batch| {
                    b.iter(|| {
                        black_box(
                            batch
                                .iter()
                                .map(|text| {
                                    rs_html::encode_quoted_attribute(black_box(*text)).len()
                                })
                                .sum::<usize>(),
                        )
                    });
                },
            );

            group.bench_with_input(
                BenchmarkId::new(format!("rayon/{}", sample.name), batch_size),
                &batch,
                |b, batch| {
                    b.iter(|| {
                        black_box(
                            rs_html::encode_quoted_attribute_many(black_box(batch))
                                .iter()
                                .map(|text| text.len())
                                .sum::<usize>(),
                        )
                    });
                },
            );
        }
    }

    group.finish();
}

fn bench_decode_html_entities_many(c: &mut Criterion) {
    let threads = rayon::current_num_threads();
    let mut group = c.benchmark_group(format!("rayon_decode_html_entities_many_t{threads}"));

    for sample in DECODE_SAMPLES {
        for batch_size in BATCH_SIZES {
            let batch = make_batch(sample, batch_size);
            group.throughput(Throughput::Bytes(total_bytes(&batch)));

            group.bench_with_input(
                BenchmarkId::new(format!("seq/{}", sample.name), batch_size),
                &batch,
                |b, batch| {
                    b.iter(|| {
                        black_box(
                            batch
                                .iter()
                                .map(|text| rs_html::decode_html_entities(black_box(*text)).len())
                                .sum::<usize>(),
                        )
                    });
                },
            );

            group.bench_with_input(
                BenchmarkId::new(format!("rayon/{}", sample.name), batch_size),
                &batch,
                |b, batch| {
                    b.iter(|| {
                        black_box(
                            rs_html::decode_html_entities_many(black_box(batch))
                                .iter()
                                .map(|text| text.len())
                                .sum::<usize>(),
                        )
                    });
                },
            );
        }
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_encode_text_many,
    bench_encode_quoted_attribute_many,
    bench_decode_html_entities_many,
);
criterion_main!(benches);
