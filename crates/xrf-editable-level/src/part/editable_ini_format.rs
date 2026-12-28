use xrf_ini::{IniEncoding, IniFormat, IniRepeatedKey};

/// Format of the Level Editor's text files, which `CInifile::save_as` of the engine and the SDK writes (`xr_ini.cpp`).
///
/// Windows-1251, `\r\n`, fields as `%8s%-32s = %-32s` trimmed at the right, a one-space line after each section, and
/// `strcmp` order. Quoted values may span lines, and a repeated key keeps its last value, as in the engine.
///
/// Values are written as set, without the engine's reformatting. The README lists where reading a hand-edited file
/// differs from the engine.
pub const EDITABLE_INI_FORMAT: IniFormat = IniFormat {
  encoding: IniEncoding::Windows1251,
  line_end: "\r\n",
  field_indent: 8,
  column_width: 32,
  section_end: Some(" "),
  is_multiline_quoted: true,
  repeated_key: IniRepeatedKey::LastValueKept,
  is_sorted: true,
};

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_ini::IniFile;
  use xrf_text::XrayEncoding;

  use crate::part::editable_ini_format::EDITABLE_INI_FORMAT;

  // As the Level Editor saves: a value spanning lines, Cyrillic, an empty value and a key longer than the column.
  const SAVED: &str = concat!(
    "[guid]\r\n",
    "        guid_g0                          = 5065284203709945560\r\n",
    " \r\n",
    "[object_12_spawndata]\r\n",
    "        000024                           = \"[logic]\r\n",
    "cfg = scripts\\labx8\\a.ltx ; kept\r\n",
    "\r\n",
    "story_id = lift\"\r\n",
    "        a_key_longer_than_the_thirty_two_columns = 1\r\n",
    "        name                             =\r\n",
    "        owner                            = Кордон\r\n",
    " \r\n",
  );

  #[test]
  fn a_saved_file_comes_back_byte_for_byte() -> XrfResult {
    let bytes: Vec<u8> = XrayEncoding::WINDOWS_1251.encode(SAVED)?;
    let file: IniFile = IniFile::read_from_bytes_as(&bytes, &EDITABLE_INI_FORMAT)?;

    assert_eq!(file.get("object_12_spawndata", "owner"), Some("Кордон"));
    assert_eq!(file.write_to_bytes_as(&EDITABLE_INI_FORMAT)?, bytes);

    Ok(())
  }
}
