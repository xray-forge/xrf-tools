use xrf_definition::{
  DefinitionIssues, DefinitionKindParts, DefinitionLayer, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaRules, LtxSchemaSet, LtxSchemaWriter};

use crate::schema::SoundSchemas;

fn check(text: &str) -> Vec<String> {
  let schemas: LtxSchemaSet = SoundSchemas::create();
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let layer: DefinitionLayer = DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("weapons.ltx"),
      bytes: text.as_bytes().to_vec(),
    }],
  };
  let mut tree: DefinitionTree = DefinitionTree::read(&[layer], &DefinitionKindParts::from(&schemas), &mut issues);

  DefinitionTreeChecker::check(&mut tree, &schemas, &mut issues);

  issues.iter().map(ToString::to_string).collect()
}

#[test]
fn schemas_break_no_rule_and_read_back_from_their_file() {
  let schemas: LtxSchemaSet = SoundSchemas::create();
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_text("sound.schema.ltx", &LtxSchemaWriter::write(&schemas));

  let reading = reader.read();

  assert!(LtxSchemaRules::check(&schemas).is_empty());
  assert!(reading.issues.is_empty(), "{:?}", reading.issues);
  assert_eq!(reading.schemas, schemas);
}

#[test]
fn schemas_take_presets_and_rules_and_refuse_what_is_none() {
  let preset: &str = "[sound_preset.gunshot]\nmin_distance = 5\nis_occluded = false\n";
  let rules: &str = "[sound_rule.ak74]\ndirectory = weapons\\ak74\npreset = gunshot\n\n\
                     [sound_rule.ak74_reload]\nfiles = weapons\\ak74\\reload*, weapons\\ak74\\draw\nvolume = 0.5\n";

  assert_eq!(check(&format!("{preset}\n{rules}")), Vec::<String>::new());
  assert_eq!(check(rules).len(), 1, "the preset is missing: {:?}", check(rules));

  let issues: Vec<String> = check("[sound_rule.ak74]\ndirectory = weapons\\ak74\nvolume = -1\nmax_distanse = 5\n");

  assert_eq!(issues.len(), 2, "{issues:?}");
}
