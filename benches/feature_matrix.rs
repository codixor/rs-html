use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

#[derive(Clone, Copy)]
struct Sample {
    name: &'static str,
    text: &'static str,
}

const ENCODE_SAMPLES: [Sample; 3] = [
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
    Sample {
        name: "dense",
        text: concat!(
            "&&<<>>\"\"''//&&<<>>\"\"''//",
            "&&<<>>\"\"''//&&<<>>\"\"''//",
            "&&<<>>\"\"''//&&<<>>\"\"''//"
        ),
    },
];

const UNQUOTED_ATTRIBUTE_SAMPLES: [Sample; 3] = [
    Sample {
        name: "plain",
        text: "helloWorld123simpleToken",
    },
    Sample {
        name: "mixed",
        text: "Hello world! token=value&next=<tag>",
    },
    Sample {
        name: "dense",
        text: " !\"#$%&'()*+,/:;<=>?@[\\]^`{|}~ ",
    },
];

const COMMENT_SAMPLES: [Sample; 2] = [
    Sample {
        name: "plain",
        text: "safe comment body with plain text",
    },
    Sample {
        name: "escaped",
        text: ">comment->&safe and another --> edge",
    },
];

const DECODE_SAMPLES: [Sample; 3] = [
    Sample {
        name: "plain",
        text: concat!(
            "The quick brown fox jumps over the lazy dog. ",
            "This decode case should stay on the fast borrowed path."
        ),
    },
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

const ATTRIBUTE_DECODE_SAMPLES: [Sample; 2] = [
    Sample {
        name: "guarded",
        text: "&amp=token and &nbspx stay guarded",
    },
    Sample {
        name: "decoded",
        text: "rock &amp; roll &#169; and &#128; together",
    },
];

fn bench_encode_text(c: &mut Criterion) {
    let mut group = c.benchmark_group("encode_text");
    for sample in ENCODE_SAMPLES {
        group.throughput(Throughput::Bytes(sample.text.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("cow", sample.name),
            &sample,
            |b, sample| b.iter(|| black_box(rs_html::encode_text(&black_box(sample.text)).len())),
        );

        group.bench_with_input(
            BenchmarkId::new("vec", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len() * 8);
                b.iter(|| {
                    output.clear();
                    let encoded = rs_html::encode_text_to_vec(black_box(sample.text), &mut output);
                    black_box(encoded.len())
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("writer", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len() * 8);
                b.iter(|| {
                    output.clear();
                    rs_html::encode_text_to_writer(black_box(sample.text), &mut output)
                        .expect("writer encode should succeed");
                    black_box(output.len())
                });
            },
        );
    }
    group.finish();
}

fn bench_encode_quoted_attribute(c: &mut Criterion) {
    let mut group = c.benchmark_group("encode_quoted_attribute");
    for sample in ENCODE_SAMPLES {
        group.throughput(Throughput::Bytes(sample.text.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("cow", sample.name),
            &sample,
            |b, sample| {
                b.iter(|| {
                    black_box(rs_html::encode_quoted_attribute(&black_box(sample.text)).len())
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("vec", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len() * 8);
                b.iter(|| {
                    output.clear();
                    let encoded = rs_html::encode_quoted_attribute_to_vec(
                        black_box(sample.text),
                        &mut output,
                    );
                    black_box(encoded.len())
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("writer", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len() * 8);
                b.iter(|| {
                    output.clear();
                    rs_html::encode_quoted_attribute_to_writer(black_box(sample.text), &mut output)
                        .expect("writer encode should succeed");
                    black_box(output.len())
                });
            },
        );
    }
    group.finish();
}

fn bench_encode_unquoted_attribute(c: &mut Criterion) {
    let mut group = c.benchmark_group("encode_unquoted_attribute");
    for sample in UNQUOTED_ATTRIBUTE_SAMPLES {
        group.throughput(Throughput::Bytes(sample.text.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("cow", sample.name),
            &sample,
            |b, sample| {
                b.iter(|| {
                    black_box(rs_html::encode_unquoted_attribute(&black_box(sample.text)).len())
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("vec", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len() * 8);
                b.iter(|| {
                    output.clear();
                    let encoded = rs_html::encode_unquoted_attribute_to_vec(
                        black_box(sample.text),
                        &mut output,
                    );
                    black_box(encoded.len())
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("writer", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len() * 8);
                b.iter(|| {
                    output.clear();
                    rs_html::encode_unquoted_attribute_to_writer(
                        black_box(sample.text),
                        &mut output,
                    )
                    .expect("writer encode should succeed");
                    black_box(output.len())
                });
            },
        );
    }
    group.finish();
}

fn bench_encode_comment(c: &mut Criterion) {
    let mut group = c.benchmark_group("encode_comment");
    for sample in COMMENT_SAMPLES {
        group.throughput(Throughput::Bytes(sample.text.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("cow", sample.name),
            &sample,
            |b, sample| {
                b.iter(|| black_box(rs_html::encode_comment(&black_box(sample.text)).len()));
            },
        );

        group.bench_with_input(
            BenchmarkId::new("vec", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len() * 8);
                b.iter(|| {
                    output.clear();
                    let encoded =
                        rs_html::encode_comment_to_vec(black_box(sample.text), &mut output);
                    black_box(encoded.len())
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("writer", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len() * 8);
                b.iter(|| {
                    output.clear();
                    rs_html::encode_comment_to_writer(black_box(sample.text), &mut output)
                        .expect("writer encode should succeed");
                    black_box(output.len())
                });
            },
        );
    }
    group.finish();
}

fn bench_decode_html_entities(c: &mut Criterion) {
    let mut group = c.benchmark_group("decode_html_entities");
    for sample in DECODE_SAMPLES {
        group.throughput(Throughput::Bytes(sample.text.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("cow", sample.name),
            &sample,
            |b, sample| {
                b.iter(|| black_box(rs_html::decode_html_entities(&black_box(sample.text)).len()));
            },
        );

        group.bench_with_input(
            BenchmarkId::new("vec", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len());
                b.iter(|| {
                    output.clear();
                    let decoded =
                        rs_html::decode_html_entities_to_vec(black_box(sample.text), &mut output);
                    black_box(decoded.len())
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("writer", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len());
                b.iter(|| {
                    output.clear();
                    rs_html::decode_html_entities_to_writer(black_box(sample.text), &mut output)
                        .expect("writer decode should succeed");
                    black_box(output.len())
                });
            },
        );
    }
    group.finish();
}

fn bench_decode_html_entities_in_attribute(c: &mut Criterion) {
    let mut group = c.benchmark_group("decode_html_entities_in_attribute");
    for sample in ATTRIBUTE_DECODE_SAMPLES {
        group.throughput(Throughput::Bytes(sample.text.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("cow", sample.name),
            &sample,
            |b, sample| {
                b.iter(|| {
                    black_box(
                        rs_html::decode_html_entities_in_attribute(&black_box(sample.text)).len(),
                    )
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("vec", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len());
                b.iter(|| {
                    output.clear();
                    let decoded = rs_html::decode_html_entities_in_attribute_to_vec(
                        black_box(sample.text),
                        &mut output,
                    );
                    black_box(decoded.len())
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("writer", sample.name),
            &sample,
            |b, sample| {
                let mut output = Vec::with_capacity(sample.text.len());
                b.iter(|| {
                    output.clear();
                    rs_html::decode_html_entities_in_attribute_to_writer(
                        black_box(sample.text),
                        &mut output,
                    )
                    .expect("writer decode should succeed");
                    black_box(output.len())
                });
            },
        );
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_encode_text,
    bench_encode_quoted_attribute,
    bench_encode_unquoted_attribute,
    bench_encode_comment,
    bench_decode_html_entities,
    bench_decode_html_entities_in_attribute,
);
criterion_main!(benches);
