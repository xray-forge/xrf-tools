//! What reading and writing game XML costs, once per file a tool loads: dialogs and string tables an editor opens with
//! their source ranges, character descriptions read with their includes spliced in, texture descriptions read as a
//! tree, and every value a writer escapes on save.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_text::XrayEncoding;
use xrf_xml::{XmlDocument, XmlEngineSource, XmlEscape, XmlParseOptions, XmlSourceDocument};

/// Dialogs in a dialog file, about `dialogs_jupiter.xml`'s 340 KB.
const DIALOGS: usize = 600;

/// Phrases a dialog holds.
const PHRASES: usize = 8;

/// Strings in a string table, about a large `st_dialogs_*.xml`.
const STRINGS: usize = 2_000;

/// Characters in a character description, about `character_desc_general.xml`.
const CHARACTERS: usize = 200;

/// Textures in a texture description, about `ui_common.xml`'s 46 KB.
const TEXTURES: usize = 600;

/// A translated line as string tables hold them: Cyrillic, a bare ampersand and quotes a writer leaves raw.
const LINE: &str =
  "Слушай, \"сталкер\": патроны & аптечки - у Сидоровича, а мы с тобой ещё поговорим. It's late > now.";

/// A dialog file as shipped: well-formed, so it parses strictly.
fn dialogs() -> String {
  let mut text: String = String::from("<?xml version=\"1.0\" encoding=\"windows-1251\" ?>\n<game_dialogs>\n");

  for dialog in 0..DIALOGS {
    text.push_str(&format!(
      "  <dialog id=\"jup_dialog_{dialog}\">\n    <has_info>jup_info_{dialog}</has_info>\n    <dont_has_info>jup_info_{dialog}_done</dont_has_info>\n    <phrase_list>\n"
    ));

    for phrase in 0..PHRASES {
      text.push_str(&format!(
        "      <phrase id=\"{phrase}\">\n        <text>jup_dialog_{dialog}_{phrase}</text>\n        <next>{}</next>\n      </phrase>\n",
        phrase + 1
      ));
    }

    text.push_str("    </phrase_list>\n  </dialog>\n");
  }

  text.push_str("</game_dialogs>\n");
  text
}

/// A string table as shipped mods write one: a comment banner above the declaration and bare ampersands in the text, so
/// it parses through the repaired copy.
fn string_table() -> String {
  let mut text: String = String::from(
    "<!-- ---------- strings ---------- -->\n<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n<string_table>\n",
  );

  for string in 0..STRINGS {
    text.push_str(&format!(
      "  <string id=\"st_dialog_{string}\">\n    <text>{LINE}</text>\n  </string>\n"
    ));
  }

  text.push_str("</string_table>\n");
  text
}

/// A character description's windows-1251 bytes, each character including the shared dialog list, and that list's.
fn character_description() -> (Vec<u8>, Vec<u8>) {
  let mut text: String = String::from("<?xml version=\"1.0\" encoding=\"windows-1251\" ?>\n<xml>\n");

  for character in 0..CHARACTERS {
    text.push_str(&format!(
      "  <specific_character id=\"stalker_{character}\" team_default=\"1\">\n    <name>st_stalker_name_{character}</name>\n    <bio>Опытный сталкер. Подробная информация отсутствует.</bio>\n    <community>stalker</community>\n    <rank>{}</rank>\n    <visual>actors\\stalker_neutral\\stalker_neutral_{}</visual>\n    <supplies>\n[spawn]\\n\nwpn_ak74=1, cond=0.75 \\n\nammo_5.45x39_fmj=3 \\n\nmedkit=2 \\n\n    </supplies>\n#include \"gameplay\\character_dialogs.xml\"\n  </specific_character>\n",
      character * 7 % 1000,
      character % 4 + 1
    ));
  }

  text.push_str("</xml>\n");

  let dialogs: &str = "<?xml version=\"1.0\" encoding=\"windows-1251\" ?>\n    <actor_dialog>dm_hello_dialog</actor_dialog>\n    <actor_dialog>dm_init_trader</actor_dialog>\n    <actor_dialog>dm_bribe</actor_dialog>\n";
  let encode = |text: &str| XrayEncoding::WINDOWS_1251.encode(text).expect("encodes");

  (encode(&text), encode(dialogs))
}

/// A texture description's bytes: one atlas and its regions, read as a tree.
fn texture_description() -> Vec<u8> {
  let mut text: String = String::from("<w>\n  <file name=\"ui\\ui_common\">\n");

  for texture in 0..TEXTURES {
    text.push_str(&format!(
      "    <texture id=\"ui_common_{texture}\" x=\"{}\" y=\"{}\" width=\"17\" height=\"17\"/>\n",
      texture * 17 % 1024,
      texture * 17 / 1024 * 17
    ));
  }

  text.push_str("  </file>\n</w>\n");
  text.into_bytes()
}

fn bench_source(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("source");

  for (name, text) in [("dialogs", dialogs()), ("string_table", string_table())] {
    XmlSourceDocument::parse(text.clone()).expect("parses");

    group.throughput(Throughput::Bytes(text.len() as u64));
    group.bench_function(format!("parse/{name}"), |bencher| {
      bencher.iter_batched(
        || text.clone(),
        |text| black_box(XmlSourceDocument::parse(text).expect("parses")),
        BatchSize::LargeInput,
      );
    });
  }

  group.finish();
}

fn bench_engine(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("engine");
  let (source, dialogs) = character_description();
  let mut read = |_: &str| Ok(dialogs.clone());
  let document: XmlSourceDocument = XmlEngineSource::parse(&source, &mut read).expect("parses");

  assert_eq!(document.elements_named("actor_dialog").count(), CHARACTERS * 3);

  group.throughput(Throughput::Bytes(source.len() as u64));
  group.bench_function("parse/character_description", |bencher| {
    bencher.iter(|| black_box(XmlEngineSource::parse(black_box(&source), &mut read).expect("parses")));
  });

  group.finish();
}

fn bench_document(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("document");
  let bytes: Vec<u8> = texture_description();

  assert_eq!(
    XmlDocument::parse_bytes(&bytes, XmlParseOptions::default())
      .expect("parses")
      .elements_named("texture")
      .count(),
    TEXTURES
  );

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function("parse_bytes/texture_description", |bencher| {
    bencher
      .iter(|| black_box(XmlDocument::parse_bytes(black_box(&bytes), XmlParseOptions::default()).expect("parses")));
  });

  group.finish();
}

fn bench_escape(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("escape");

  group.throughput(Throughput::Elements(1));
  group.bench_function("text", |bencher| {
    bencher.iter(|| black_box(XmlEscape::text(black_box(LINE))));
  });
  group.bench_function("attribute", |bencher| {
    bencher.iter(|| black_box(XmlEscape::attribute(black_box(LINE))));
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_source, bench_engine, bench_document, bench_escape
}
criterion_main!(benches);
