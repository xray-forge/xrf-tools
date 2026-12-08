//! What reading a scheme file's declarations and judging values against them costs.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_ltx::{Ltx, LtxFieldScheme, LtxSchemeParser, LtxSectionSchemes};

/// Section schemes to declare, about a large mod's scheme set.
const SCHEME_COUNT: usize = 256;

/// A field's declared type and a value it accepts.
struct Field {
  name: &'static str,
  declared: &'static str,
  value: &'static str,
}

/// One field of every kind a weapon or item scheme declares, each with a value that passes.
const FIELDS: [Field; 12] = [
  Field {
    name: "cost",
    declared: "u32",
    value: "4000",
  },
  Field {
    name: "weight",
    declared: "f32",
    value: "3.25",
  },
  Field {
    name: "slot",
    declared: "i8",
    value: "2",
  },
  Field {
    name: "quest_item",
    declared: "?bool",
    value: "false",
  },
  Field {
    name: "position",
    declared: "vector",
    value: "0.1, -0.25, 1.5",
  },
  Field {
    name: "color",
    declared: "rgba",
    value: "255, 128, 64, 255",
  },
  Field {
    name: "kind",
    declared: "enum:pistol,rifle,shotgun,sniper",
    value: "rifle",
  },
  Field {
    name: "ammo_class",
    declared: "section[]",
    value: "ammo_a, ammo_b",
  },
  Field {
    name: "description",
    declared: "string",
    value: "st_wpn_ak74_descr",
  },
  Field {
    name: "on_use",
    declared: "condlist",
    value: "{+info -other =actor_on_level(pripyat)} enabled, disabled",
  },
  Field {
    name: "grenade_class",
    declared: "?section[]",
    value: "",
  },
  Field {
    name: "fire_modes",
    declared: "tuple:i32,i32",
    value: "1, -1",
  },
];

/// A scheme file of `count` section schemes, each declaring every field of [`FIELDS`].
fn scheme_text(count: usize) -> String {
  let mut text: String = String::new();

  for scheme in 0..count {
    text.push_str(&format!("[$item_{scheme:03}]\n$strict = true\n"));

    for field in &FIELDS {
      text.push_str(&format!("{} = {}\n", field.name, field.declared));
    }
  }

  text
}

fn bench_scheme(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("scheme");
  let text: String = scheme_text(SCHEME_COUNT);
  let declared: Ltx = Ltx::read_from_str(&text).expect("the scheme file to read");
  let schemes: LtxSectionSchemes = LtxSchemeParser::parse_from_ltx(&declared).expect("the schemes to parse");

  assert_eq!(schemes.len(), SCHEME_COUNT);

  group.throughput(Throughput::Elements(SCHEME_COUNT as u64));
  group.bench_function(BenchmarkId::new("parse_from_ltx", SCHEME_COUNT), |bencher| {
    bencher.iter(|| black_box(LtxSchemeParser::parse_from_ltx(black_box(&declared))));
  });

  // The config being judged, holding the sections the `section` fields name.
  let config: Ltx = Ltx::read_from_str("[ammo_a]\n[ammo_b]\n").expect("the config to read");
  let scheme: Vec<&LtxFieldScheme> = FIELDS
    .iter()
    .map(|field| &schemes["$item_000"].fields[field.name])
    .collect();

  for (field_scheme, field) in scheme.iter().zip(&FIELDS) {
    assert_eq!(
      field_scheme.validate_value(&config, field.value),
      Ok(()),
      "{}",
      field.name
    );
  }

  // Every field of one section, as verifying a config judges each section that names a scheme.
  group.throughput(Throughput::Elements(FIELDS.len() as u64));
  group.bench_function("validate_section", |bencher| {
    bencher.iter(|| {
      for (field_scheme, field) in scheme.iter().zip(&FIELDS) {
        black_box(
          field_scheme
            .validate_value(black_box(&config), black_box(field.value))
            .is_ok(),
        );
      }
    });
  });

  group.finish();
}

criterion_group!(benches, bench_scheme);
criterion_main!(benches);
