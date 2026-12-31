use xrf_definition::DefinitionSource;

use crate::ExistingSoundFiles;

const RULES: (&str, &str) = ("weapons.ltx", "[sound_preset.near]\nmax_distance = 20\n");
const SHOT: (&str, &str) = ("named.ltx", "[sound.shot]\nfiles = sounds\\shot.ogg\n");

fn sources(files: &[(&str, &str)]) -> Vec<DefinitionSource> {
  files
    .iter()
    .map(|(path, text)| DefinitionSource {
      path: String::from(*path),
      bytes: text.as_bytes().to_vec(),
    })
    .collect()
}

#[test]
fn only_files_with_a_preset_or_a_rule_are_replaced() {
  let existing: ExistingSoundFiles = ExistingSoundFiles::new(sources(&[
    RULES,
    ("rules.ltx", "[sound_rule.a]\ndirectory = a\n"),
    (
      "mixed.ltx",
      "[sound.b]\nfiles = sounds\\b.ogg\n\n[sound_rule.b]\ndirectory = b\n",
    ),
    SHOT,
    ("broken.ltx", "[[sound_rule.c\n"),
    ("misspelt.ltx", "[sonud.d]\nfiles = sounds\\d.ogg\n"),
  ]));

  assert_eq!(
    existing.list_replaced().collect::<Vec<&str>>(),
    ["weapons.ltx", "rules.ltx", "mixed.ltx"]
  );
}

#[test]
fn a_kept_file_is_refused_beside_new_ones_that_it_does_not_read_with() {
  let check = |existing: &[(&str, &str)], written: &[(&str, &str)]| {
    ExistingSoundFiles::new(sources(existing))
      .check_beside(&sources(written))
      .err()
      .map(|error| error.to_string())
      .unwrap_or_default()
  };
  let preset: (&str, &str) = ("hand.ltx", "[sound.hand]\nfiles = sounds\\hand.ogg\npreset = near\n");

  assert_eq!(
    check(&[SHOT], &[("weapons.ltx", "[sound_rule.a]\ndirectory = a\n")]),
    ""
  );
  assert_eq!(check(&[preset], &[RULES]), "", "a new file has the preset");
  assert!(check(&[preset, RULES], &[]).contains("hand.ltx:3: failure: [sound.hand] preset: "));
  assert!(check(&[("hand.ltx", SHOT.1)], &[SHOT]).contains("[sound.shot]"));
  assert_eq!(
    check(&[("NAMED.ltx", SHOT.1)], &[SHOT]),
    "",
    "the new file takes its place"
  );
  assert!(check(&[("broken.ltx", "[[sound_rule.c\n")], &[SHOT]).contains("broken.ltx:1: failure: "));
}
