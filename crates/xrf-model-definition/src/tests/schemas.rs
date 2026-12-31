use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaRules, LtxSchemaSet, LtxSchemaWriter};

use crate::model::ModelName;
use crate::schema::ModelSchemas;

#[test]
fn a_name_never_ends_before_a_part_of_any_kind() {
  let schemas: LtxSchemaSet = ModelSchemas::create();

  for (kind, schema) in schemas.list_kinds() {
    for (part, _) in schema.fields.iter().filter(|(_, it)| schemas.holds_parts(&it.value)) {
      assert_eq!(
        ModelName::of_place(&format!("models\\props\\{part}\\box")),
        format!("props.{part}_.box"),
        "{kind}"
      );
    }
  }
}

#[test]
fn schemas_break_no_rule_and_read_back_from_their_file() {
  let schemas: LtxSchemaSet = ModelSchemas::create();
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_text("model.schema.ltx", &LtxSchemaWriter::write(&schemas));

  let reading = reader.read();

  assert!(LtxSchemaRules::check(&schemas).is_empty());
  assert!(reading.issues.is_empty(), "{:?}", reading.issues);
  assert_eq!(reading.schemas, schemas);
}
