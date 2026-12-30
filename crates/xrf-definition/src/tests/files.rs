//! Parsing of single files.

use crate::names::definition_key::DefinitionKey;
use crate::source::definition_layer::DefinitionLayer;
use crate::source::definition_source::DefinitionSource;
use crate::tests::fixtures::{BASE, Loaded, RIFLE, load, load_layers, load_mod};

#[test]
fn a_name_inside_a_record_is_checked_at_any_depth() {
  assert_eq!(
    load("[weapon.a]\nfire = { rate = { Slow = 1 } }\n").lines(),
    ["base.ltx:2: failure: [weapon.a] fire: 'Slow' is no name: write lowercase letters, digits, '_' and '-'"]
  );
}

#[test]
fn a_header_names_a_kind_and_a_definition_in_lowercase() {
  let tell = |header: &str| load(&format!("\n{header}\nrate = 1\n")).lines();

  assert_eq!(
    tell("[wpn_ak74]"),
    ["base.ltx:2: failure: [wpn_ak74]: a header names a kind and a definition, split by a dot: [weapon.wpn_ak74]"]
  );
  assert_eq!(
    tell("[weapon.WPN]"),
    ["base.ltx:2: failure: [weapon.WPN]: 'WPN' is no name: write lowercase letters, digits, '_' and '-'"]
  );

  for header in [
    "[weapon.]",
    "[.a]",
    "[weapon.a.]",
    "[weapon.a..b]",
    "[weapon.a]:weapon.b",
    "@[weapon.a]",
    "!![weapon.a.fire]",
    "[weapon.a].fire",
    "[weapon.a] fire",
  ] {
    let lines: Vec<String> = tell(header);

    assert!(
      lines.len() == 1 && lines[0].starts_with("base.ltx:2: failure: "),
      "{header}: {lines:?}"
    );
  }

  assert!(tell("@[weapon.a]:weapon.b")[0].contains("'@' would declare what is missing"));
}

#[test]
fn a_line_says_one_thing_under_a_header_it_fits() {
  assert_eq!(
    load(
      "\
rate = 1
#include \"other.ltx\"
[weapon.a]
fire.rate
>fire.modes = single
![weapon.a]
!fire.rate = 1
>fire.modes =
"
    )
    .lines(),
    [
      "base.ltx:1: failure: 'rate' stands before any header, so it belongs to no definition",
      "base.ltx:2: failure: a definition file includes no other: each is read on its own",
      "base.ltx:4: failure: [weapon.a] fire.rate: has no value: write 'name = value'",
      "base.ltx:5: failure: [weapon.a] fire.modes: '>' changes a field, which only a patch does: mark the header with '!'",
      "base.ltx:7: failure: [weapon.a] fire.rate: is unset and given a value at once: write one of the two",
      "base.ltx:8: failure: [weapon.a] fire.modes: names nothing to add or remove",
    ]
  );
}

#[test]
fn a_file_that_does_not_parse_is_told_alone_with_its_line() {
  assert_eq!(
    load_mod("; a patch\n![weapon.wpn_ak74\nfire.rate = 600\n").lines(),
    ["mod.ltx:2: failure: Failed to parse section statement without closing bracket ']'"]
  );
}

#[test]
fn a_file_is_utf_8_with_or_without_its_mark() {
  let read = |bytes: Vec<u8>| {
    load_layers(&[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from(BASE),
        bytes,
      }],
    }])
  };

  assert!(read([b"\xEF\xBB\xBF", RIFLE.as_bytes()].concat()).issues.is_empty());
  assert_eq!(
    read(b"[effect.a]\n; \xE4\xE0\nkind = timed\n".to_vec()).lines(),
    ["base.ltx:2: failure: the text is not UTF-8: save the file in that encoding"]
  );
}

#[test]
fn text_that_nothing_reads_is_refused() {
  assert_eq!(
    load_mod("![weapon.wpn_ak74].fire ; faster\nrate = 600\n").lines(),
    ["mod.ltx:1: failure: [weapon.wpn_ak74]: '.fire' stands after the bracket, where nothing reads it"]
  );

  for value in [
    "dynamics/audit // a comment",
    "https://example",
    "a//b",
    "a / b // c",
    "[a, \"b/c\"] // d",
  ] {
    assert_eq!(
      load(&format!(
        "[effect.a]\nkind = instant\nchanges.1 = {{ attribute = a, amount = 1 }}\n[weapon.a]\non_hit = {value}\n"
      ))
      .lines(),
      [
        "base.ltx:5: failure: [weapon.a] on_hit: holds '//' outside quotes: write a comment after ';', or quote the text"
      ],
      "{value}"
    );
  }

  let effect: DefinitionKey = DefinitionKey {
    kind: String::from("effect"),
    name: String::from("a"),
  };
  let read: Loaded = load(
    "\
[effect.a] // one
kind = instant // two
; https://three
changes.1 = { attribute = \"a//b\", amount = 1 }
",
  );

  assert_eq!(read.lines(), [""; 0]);
  assert_eq!(
    read.find(&effect, "changes.1.attribute"),
    Some((String::from("\"a//b\""), String::from("base.ltx:4")))
  );
  assert_eq!(
    load("[effect.a]\nkind = instant\nchanges.1 = { attribute = \"a//b\", amount = 1 } ; note\n").lines(),
    [
      "base.ltx:3: failure: [effect.a] changes.1: has a comment that is read as text, since the quotes before it hold \
       ';' or '//': give the comment a line of its own"
    ]
  );
}
