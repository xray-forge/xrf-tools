//! Schemas read from text.

use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::read::ltx_schema_reader::LtxSchemaReader;
use crate::read::ltx_schema_reading::LtxSchemaReading;

/// Reads `files`, each a path and its text.
pub(crate) fn read_files(files: &[(&str, &str)]) -> LtxSchemaReading {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  for (path, text) in files {
    reader.add_text(path, text);
  }

  reader.read()
}

/// Reads one file of `lines` below its dialect, so the first of them is line 2.
pub(crate) fn read(lines: &str) -> LtxSchemaReading {
  read_files(&[("a.schema.ltx", &format!("@dialect = 1\n{lines}\n"))])
}

/// Returns each issue of `reading` as a line.
pub(crate) fn list_issues(reading: &LtxSchemaReading) -> Vec<String> {
  reading.issues.iter().map(ToString::to_string).collect()
}

/// Reads `lines`, which have no issue.
pub(crate) fn read_clean(lines: &str) -> LtxSchemaSet {
  let reading: LtxSchemaReading = read(lines);

  assert_eq!(list_issues(&reading), Vec::<String>::new());

  reading.schemas
}
