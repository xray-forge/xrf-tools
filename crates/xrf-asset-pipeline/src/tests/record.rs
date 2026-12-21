use std::collections::BTreeMap;

use xrf_error::XrfResult;
use xrf_hash::{ContentKey, DigestHex};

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

  // Each file's digest is its content key in lowercase hex.
  let abc: String = DigestHex(&ContentKey::of(b"abc")).to_string();

  assert_eq!(
    xrf_fs::read_to_string(trees.gamedata.join(RawdataRecord::FILE_NAME))?,
    format!(
      "{{\n  \"schema\": 1,\n  \"seed\": {{\n    \"tool\": \"1.0.0\",\n    \"excluded\": [\n      \"levels/mp_*\"\n    \
       ]\n  }},\n  \"files\": {{\n    \"configs/a.ltx\": {{\"seeded\":\"{abc}\"}},\n    \"textures/b.dds\": \
       {{\"seeded\":\"{abc}\"}}\n  }}\n}}\n"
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
