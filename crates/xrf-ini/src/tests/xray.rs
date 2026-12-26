use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;
use xrf_text::XrayEncoding;

use crate::ini_encoding::IniEncoding;
use crate::ini_field::IniField;
use crate::ini_file::IniFile;
use crate::ini_format::IniFormat;
use crate::ini_override::IniOverride;
use crate::ini_section::IniSection;

// As `CInifile::save_as` writes: a key longer than the column, an empty value, Cyrillic, and a value spanning lines.
const SAVED: &str = concat!(
  "[guid]\r\n",
  "        guid_g0                          = 5065284203709945560\r\n",
  " \r\n",
  "[object_12_spawndata]\r\n",
  "        000024                           = \"[logic]\r\n",
  "cfg = scripts\\labx8\\a.ltx ; kept\r\n",
  "\r\n",
  "[story_object]\r\n",
  "story_id = lift\"\r\n",
  "        000025                           = -1\r\n",
  "        a_key_longer_than_the_thirty_two_columns = 1\r\n",
  "        name                             =\r\n",
  "        owner                            = Кордон\r\n",
  "        position                         = -43.298708, -20.553184, 67.121576\r\n",
  " \r\n",
);

#[test]
fn a_saved_file_comes_back_byte_for_byte() -> XrfResult {
  let bytes: Vec<u8> = XrayEncoding::WINDOWS_1251.encode(SAVED)?;
  let file: IniFile = IniFile::read_from_bytes_as(&bytes, &IniFormat::XRAY_SAVE_AS)?;

  assert_eq!(
    file.get("object_12_spawndata", "000024"),
    Some("\"[logic]\r\ncfg = scripts\\labx8\\a.ltx ; kept\r\n\r\n[story_object]\r\nstory_id = lift\"")
  );
  assert_eq!(file.get("object_12_spawndata", "name"), Some(""));
  assert_eq!(file.get("object_12_spawndata", "owner"), Some("Кордон"));
  assert_eq!(file.write_to_bytes_as(&IniFormat::XRAY_SAVE_AS)?, bytes);

  Ok(())
}

#[test]
fn writes_sections_and_fields_in_strcmp_order() -> XrfResult {
  let mut file: IniFile = IniFile::default();

  file.section_mut("object_2").set("b", "1");
  file.section_mut("object_10").set("z", "1");
  file.section_mut("object_10").set("a", "1");
  file.section_mut("object_1_attached_0").set("k", "1");

  let text: String = file.write_to_string_as(&IniFormat::XRAY_SAVE_AS)?;
  let names: Vec<&str> = text.lines().filter(|line| line.starts_with('[')).collect();

  assert_eq!(names, vec!["[object_10]", "[object_1_attached_0]", "[object_2]"]);
  assert!(text.find("        a ").unwrap() < text.find("        z ").unwrap());

  Ok(())
}

#[test]
fn orders_windows_1251_names_by_their_bytes() {
  // «№» is 0xB9 and «А» 0xC0 in Windows-1251, the reverse of their code point order (U+2116, U+0410).
  assert!(IniEncoding::Windows1251.encode_sort_key("№") < IniEncoding::Windows1251.encode_sort_key("А"));
  assert!(IniEncoding::Utf8.encode_sort_key("№") > IniEncoding::Utf8.encode_sort_key("А"));
}

#[test]
fn a_key_set_twice_keeps_its_last_value_and_names_the_dropped_one() -> XrfResult {
  // Some converters write a glow's `flags` twice; `CInifile::Load` keeps the second.
  let text: &str = "[object_0]\r\n flags = 1\r\n name = glow\r\n flags = 0\r\n";
  let file: IniFile = IniFile::read_from_str_as(text, &IniFormat::XRAY_SAVE_AS)?;

  assert_eq!(file.get("object_0", "flags"), Some("0"));
  assert_eq!(
    file.overridden,
    vec![IniOverride {
      section: "object_0".into(),
      key: "flags".into(),
      value: "1".into(),
      line: 4,
    }]
  );
  assert_eq!(
    file
      .write_to_string_as(&IniFormat::XRAY_SAVE_AS)?
      .matches("flags")
      .count(),
    1
  );
  assert!(IniFile::read_from_str(text).is_err(), "a plain read refuses the repeat");

  Ok(())
}

#[test]
fn refuses_a_quote_left_open_at_the_end() {
  let text: &str = "[a]\r\n        x                                = \"open\r\nstill\r\n";

  assert!(IniFile::read_from_str_as(text, &IniFormat::XRAY_SAVE_AS).is_err());
}

#[test]
fn refuses_a_line_break_outside_a_quoted_string() {
  let mut file: IniFile = IniFile::default();

  file.section_mut("a").set("x", "a\r\nb");

  assert!(file.write_to_string_as(&IniFormat::XRAY_SAVE_AS).is_err());
}

#[test]
fn a_file_written_to_a_path_reads_back() -> XrfResult {
  let path = GeneratedResources::path("xrf-ini/xray/saved.ltx");
  let file: IniFile = IniFile::read_from_str_as(SAVED, &IniFormat::XRAY_SAVE_AS)?;

  file.write_to_path_as(&path, &IniFormat::XRAY_SAVE_AS)?;

  assert_eq!(IniFile::read_from_path_as(&path, &IniFormat::XRAY_SAVE_AS)?, file);

  Ok(())
}

#[test]
fn reads_past_a_byte_order_mark_in_either_encoding() -> XrfResult {
  let bytes: Vec<u8> = [&[0xEF, 0xBB, 0xBF][..], b"[main]\r\nkey = 1\r\n"].concat();

  for format in [&IniFormat::XRAY_SAVE_AS, &IniFormat::PLAIN] {
    let file: IniFile = IniFile::read_from_bytes_as(&bytes, format)?;

    assert_eq!(file.get("main", "key"), Some("1"), "{format:?}");
  }

  Ok(())
}

#[test]
fn refuses_to_write_what_would_not_read_back_as_itself() {
  let mut sections: IniFile = IniFile::default();

  sections.section_mut("a").set("key", "1");
  // No method adds a name twice, so the test reaches the write's check through the fields.
  sections.sections.push(IniSection::new("a"));

  let mut keys: IniFile = IniFile::default();

  keys.section_mut("a").set("key", "1");
  keys.sections[0].fields.push(IniField::new("key", "2"));

  let mut quote: IniFile = IniFile::default();

  quote.section_mut("a").set("key", "\"open");

  for (file, what) in [
    (&sections, "a section twice"),
    (&keys, "a key twice"),
    (&quote, "an open quote"),
  ] {
    assert!(
      file.write_to_string_as(&IniFormat::XRAY_SAVE_AS).is_err(),
      "{what} was written"
    );
  }
}

#[test]
fn lays_a_field_out_as_the_padded_columns_save_as_prints() -> XrfResult {
  let wide_key: String = "k".repeat(40);
  let keys: [&str; 5] = ["a", "guid_g0", "ключ", "k\tey", &wide_key];
  let values: [&str; 4] = ["", "1", "значение", "1, 2,\t3"];

  for key in keys {
    for value in values {
      let mut file: IniFile = IniFile::default();

      file.section_mut("s").set(key, value);

      // `%8s%-32s = %-32s` pads by characters, as Rust's width does, and `_TrimRight` drops the trailing blanks.
      let line: String = format!("{:8}{:<32} = {:<32}", "", key, value);
      let expected: String = format!("[s]\r\n{}\r\n \r\n", line.trim_end_matches([' ', '\t']));

      assert_eq!(
        file.write_to_string_as(&IniFormat::XRAY_SAVE_AS)?,
        expected,
        "key {key:?}, value {value:?}"
      );
    }
  }

  Ok(())
}
