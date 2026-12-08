//! What reading and writing text costs: code pages, line endings, natural order, value lists and Base64.

use std::hint::black_box;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_utils::{
  LineEndings, UrlBase64, XrayEncoding, format_camel_case, natural_cmp, read_engine_integer, vector_from_string,
  vector_to_string,
};

/// Bytes in a document-sized input, about a large config or a translation file.
const DOCUMENT_SIZE: usize = 1024 * 1024;

/// Items per iteration in the per-call shapes.
const ITEMS: usize = 4096;

const W1251: XrayEncoding = XrayEncoding::WINDOWS_1251;

/// `line` repeated to about [`DOCUMENT_SIZE`] bytes.
fn document(line: &str) -> String {
  line.repeat(DOCUMENT_SIZE / line.len())
}

/// An LTX-shaped document in ASCII, the common case for configs.
fn ascii_document() -> String {
  document("[wpn_ak74]\r\ninv_weight = 3.2\r\nhit_power = 0.45, 0.47, 0.49, 0.51\r\n")
}

/// A document where every line carries Cyrillic text, as translation and dialog files do.
fn cyrillic_document() -> String {
  document("st_wpn_ak74 = Автомат Калашникова, калібр 5.45x39\r\n")
}

fn bench_encoding(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("encoding");

  for (name, text) in [("ascii", ascii_document()), ("cyrillic", cyrillic_document())] {
    let bytes: Vec<u8> = W1251.encode(&text).expect("Windows-1251 text");

    assert_eq!(W1251.decode(&bytes).expect("decodes"), text);

    group.throughput(Throughput::Bytes(bytes.len() as u64));
    group.bench_with_input(BenchmarkId::new("decode", name), &bytes, |bencher, bytes| {
      bencher.iter(|| black_box(W1251.decode(black_box(bytes)).expect("decodes")));
    });
    group.bench_with_input(BenchmarkId::new("read_to_string", name), &bytes, |bencher, bytes| {
      bencher.iter(|| black_box(W1251.read_to_string(&mut black_box(&bytes[..])).expect("decodes")));
    });
    group.bench_with_input(BenchmarkId::new("encode", name), &text, |bencher, text| {
      bencher.iter(|| black_box(W1251.encode(black_box(text)).expect("encodes")));
    });
    group.bench_with_input(BenchmarkId::new("encode_owned", name), &text, |bencher, text| {
      bencher.iter_batched(
        || text.clone(),
        |text| black_box(W1251.encode_owned(text).expect("encodes")),
        BatchSize::LargeInput,
      );
    });
    group.bench_with_input(BenchmarkId::new("can_encode", name), &text, |bencher, text| {
      bencher.iter(|| black_box(W1251.can_encode(black_box(text))));
    });
  }

  // Strings a binary format stores: section names, texture and bone names, read one field at a time.
  for (name, field) in [("ascii", "wpn_ak74_hud_body"), ("cyrillic", "Калашников")] {
    let fields: Vec<Vec<u8>> = (0..ITEMS)
      .map(|_| W1251.encode(field).expect("Windows-1251 text"))
      .collect();

    group.throughput(Throughput::Elements(ITEMS as u64));
    group.bench_with_input(BenchmarkId::new("decode_field", name), &fields, |bencher, fields| {
      bencher.iter(|| {
        fields
          .iter()
          .map(|field| W1251.decode_field(black_box(field)).expect("decodes").len())
          .sum::<usize>()
      });
    });
  }

  group.finish();
}

fn bench_line_endings(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("line_endings");
  let crlf: String = ascii_document();
  let lf: String = LineEndings::normalize(&crlf);

  assert_eq!(LineEndings::detect(crlf.as_bytes()), Some(LineEndings::Crlf));
  assert_eq!(LineEndings::Crlf.apply(&lf), crlf);

  group.throughput(Throughput::Bytes(crlf.len() as u64));
  group.bench_function("detect", |bencher| {
    bencher.iter(|| black_box(LineEndings::detect(black_box(crlf.as_bytes()))));
  });
  group.bench_function("normalize_crlf", |bencher| {
    bencher.iter(|| black_box(LineEndings::normalize(black_box(&crlf))));
  });
  group.bench_function("normalize_lf", |bencher| {
    bencher.iter(|| black_box(LineEndings::normalize(black_box(&lf))));
  });
  group.bench_function("apply_crlf", |bencher| {
    bencher.iter(|| black_box(LineEndings::Crlf.apply(black_box(&lf))));
  });

  group.finish();
}

fn bench_natural_order(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("natural_order");
  // Translation ids as the translation files spell them, numbered so digit runs decide most comparisons.
  let ids: Vec<String> = (0..ITEMS)
    .map(|index| match index % 3 {
      0 => format!("st_thanks{}", ITEMS - index),
      1 => format!("jup_b{}_ufo_searching_tips_{}", index % 97, index),
      _ => format!("ammo-{}.{}x{}-fmj", index % 13, index % 7, index % 50),
    })
    .collect();

  group.throughput(Throughput::Elements(ITEMS as u64));
  group.bench_function("sort", |bencher| {
    bencher.iter_batched(
      || ids.clone(),
      |mut ids| {
        ids.sort_by(|left, right| natural_cmp(left, right));
        black_box(ids)
      },
      BatchSize::SmallInput,
    );
  });

  group.finish();
}

fn bench_values(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("values");
  let vectors: Vec<String> = (0..ITEMS)
    .map(|index| format!("{}.5, -2.25, {}.125", index, index % 10))
    .collect();
  let numbers: Vec<Vec<f32>> = vectors
    .iter()
    .map(|vector| vector_from_string(vector).expect("three numbers"))
    .collect();
  let integers: Vec<String> = (0..ITEMS).map(|index| format!(" {index}.7")).collect();
  let names: Vec<String> = (0..ITEMS).map(|index| format!("read_ogf_file_{index}")).collect();

  group.throughput(Throughput::Elements(ITEMS as u64));
  group.bench_function("vector_from_string", |bencher| {
    bencher.iter(|| {
      vectors
        .iter()
        .map(|vector| {
          vector_from_string::<f32>(black_box(vector))
            .expect("three numbers")
            .len()
        })
        .sum::<usize>()
    });
  });
  group.bench_function("vector_to_string", |bencher| {
    bencher.iter(|| {
      numbers
        .iter()
        .map(|vector| vector_to_string(black_box(vector)).len())
        .sum::<usize>()
    });
  });
  group.bench_function("read_engine_integer", |bencher| {
    bencher.iter(|| {
      integers
        .iter()
        .map(|integer| i64::from(read_engine_integer(black_box(integer))))
        .sum::<i64>()
    });
  });
  group.bench_function("format_camel_case", |bencher| {
    bencher.iter(|| {
      names
        .iter()
        .map(|name| format_camel_case(black_box(name)).len())
        .sum::<usize>()
    });
  });

  group.finish();
}

fn bench_base64(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("base64");
  // A packed record's bytes as spawn and particle exports carry them.
  let bytes: Vec<u8> = (0..64 * 1024).map(|index: u32| (index * 31 % 251) as u8).collect();
  let encoded: String = UrlBase64::encode(&bytes);

  assert_eq!(UrlBase64::decode(&encoded).expect("decodes"), bytes);

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function("encode", |bencher| {
    bencher.iter(|| black_box(UrlBase64::encode(black_box(&bytes))));
  });
  group.bench_function("decode", |bencher| {
    bencher.iter(|| black_box(UrlBase64::decode(black_box(&encoded)).expect("decodes")));
  });

  group.finish();
}

criterion_group!(
  benches,
  bench_encoding,
  bench_line_endings,
  bench_natural_order,
  bench_values,
  bench_base64
);
criterion_main!(benches);
