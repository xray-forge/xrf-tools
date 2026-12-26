use xrf_error::XrfResult;

use crate::editable_object_file::EditableObjectFile;
use crate::tests::fixtures;

fn object_with_lods(value: &[u8]) -> Vec<u8> {
  let mut lods: Vec<u8> = value.to_vec();

  lods.push(0);

  let mut body: Vec<u8> = fixtures::chunk(EditableObjectFile::VERSION_CHUNK_ID, &0x0010u16.to_le_bytes());

  body.extend(fixtures::chunk(
    EditableObjectFile::FLAGS_CHUNK_ID,
    &fixtures::words(&[0]),
  ));
  body.extend(fixtures::chunk(EditableObjectFile::LODS_CHUNK_ID, &lods));

  fixtures::file(&body)
}

#[test]
fn a_cyrillic_name_comes_back_as_its_bytes() -> XrfResult {
  // «Новая папка» in Windows-1251, a directory name of one mod-shipped object.
  let name: [u8; 11] = [0xcd, 0xee, 0xe2, 0xe0, 0xff, 0x20, 0xef, 0xe0, 0xef, 0xea, 0xe0];
  let original: Vec<u8> = object_with_lods(&name);
  let object: EditableObjectFile = EditableObjectFile::read_from_bytes(original.clone())?;

  assert_eq!(object.lods.as_deref(), Some("Новая папка"));
  assert_eq!(object.write_to_bytes()?, original);

  Ok(())
}

#[test]
fn a_name_opening_on_byte_order_mark_bytes_comes_back_as_its_bytes() -> XrfResult {
  // «п»ї» is `EF BB BF` and «яю» is `FF FE` in Windows-1251, which look like byte order marks.
  assert_lods_come_back("п»їa", &[0xef, 0xbb, 0xbf, b'a'])?;
  assert_lods_come_back("яюab", &[0xff, 0xfe, b'a', b'b'])
}

fn assert_lods_come_back(name: &str, bytes: &[u8]) -> XrfResult {
  let original: Vec<u8> = object_with_lods(bytes);
  let object: EditableObjectFile = EditableObjectFile::read_from_bytes(original.clone())?;

  assert_eq!(object.lods.as_deref(), Some(name));
  assert_eq!(object.write_to_bytes()?, original, "{name}");

  Ok(())
}
