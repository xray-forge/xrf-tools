use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaRules, LtxSchemaSet, LtxSchemaWriter};

use crate::schema::ModelSchemas;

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
