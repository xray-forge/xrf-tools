use std::collections::BTreeMap;
use std::fs;

use xrf_error::XrfResult;

use crate::record::{BuildRecord, FileDigest, RawdataFile, RawdataRecord, RawdataSeed, RecordPath};
use crate::tests::fixtures::Trees;

#[test]
fn keeps_one_file_to_a_line_and_reads_back() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "line")?;
  let record: RawdataRecord = RawdataRecord {
    seed: RawdataSeed {
      tool: String::from("1.0.0"),
      excluded: vec!["levels/mp_*".parse()?],
      kept: Vec::new(),
    },
    files: BTreeMap::from(["textures\\b.dds", "configs\\a.ltx"].map(|path| {
      (
        RecordPath::from(&Trees::path(path)),
        RawdataFile {
          seeded: FileDigest::of(b"abc"),
        },
      )
    })),
  };

  record.write(&trees.gamedata)?;

  const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

  assert_eq!(
    fs::read_to_string(trees.gamedata.join(RawdataRecord::FILE_NAME))?,
    format!(
      "{{\n  \"schema\": 1,\n  \"seed\": {{\n    \"tool\": \"1.0.0\",\n    \"excluded\": [\n      \"levels/mp_*\"\n    \
       ]\n  }},\n  \"files\": {{\n    \"configs/a.ltx\": {{\"seeded\":\"{ABC}\"}},\n    \"textures/b.dds\": \
       {{\"seeded\":\"{ABC}\"}}\n  }}\n}}\n"
    )
  );
  assert_eq!(RawdataRecord::read(&trees.gamedata)?, Some(record));

  // One with no file is written too, and reads back as it was.
  RawdataRecord::default().write(&trees.gamedata)?;

  assert_eq!(RawdataRecord::read(&trees.gamedata)?, Some(RawdataRecord::default()));

  Ok(())
}

#[test]
fn refuses_a_record_of_another_schema_or_one_naming_a_path_outside_its_tree() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "refused")?;

  assert_eq!(BuildRecord::read(&trees.gamedata)?, None);

  for text in [
    "{}",
    "not json",
    r#"{"schema":2,"seed":{"tool":"","excluded":[]},"files":{}}"#,
    r#"{"schema":1,"seed":{"tool":"","excluded":[]},"files":{"../a":{"seeded":"00"}}}"#,
    r#"{"schema":1,"seed":{"tool":"","excluded":[]},"files":{"a":{"seeded":"00"}}}"#,
  ] {
    Trees::write(&trees.gamedata, RawdataRecord::FILE_NAME, text)?;

    assert!(RawdataRecord::read(&trees.gamedata).is_err(), "{text}");
  }

  Ok(())
}
