//! Properties read and written, and the sizes of their fields.

use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

use crate::library::{
  ShaderBlenderProperty, ShaderBlenderPropertyKind, ShaderBlenderPropertyValue, ShaderBlenderToken,
};
use crate::tests::fixtures;

fn read(bytes: &[u8]) -> XrfResult<ShaderBlenderProperty> {
  ShaderBlenderProperty::read(&mut ChunkReader::from_bytes(bytes)?)
}

fn write(property: &ShaderBlenderProperty) -> XrfResult<Vec<u8>> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  property.write(&mut writer)?;

  Ok(writer.into_bytes())
}

#[test]
fn reads_each_type_as_the_value_its_payload_holds() -> XrfResult {
  assert_eq!(
    read(&fixtures::marker("General"))?.value,
    ShaderBlenderPropertyValue::Marker
  );
  assert_eq!(
    read(&fixtures::boolean("Alpha-blend", true))?.value,
    ShaderBlenderPropertyValue::Bool(true)
  );
  assert_eq!(
    read(&fixtures::integer("Alpha ref", 200, 0, 255))?.value,
    ShaderBlenderPropertyValue::Integer {
      value: 200,
      minimum: 0,
      maximum: 255
    }
  );
  assert_eq!(
    read(&fixtures::float("Height", 0.05, 0.0, 1.0))?.value,
    ShaderBlenderPropertyValue::Float {
      value: 0.05,
      minimum: 0.0,
      maximum: 1.0
    }
  );
  assert_eq!(
    read(&fixtures::text(ShaderBlenderPropertyKind::Texture, "Name", "$base0"))?.value,
    ShaderBlenderPropertyValue::Texture(String::from("$base0"))
  );
  assert_eq!(
    read(&fixtures::token("Tessellation", 1, &[(0, "NO_TESS")]))?.value,
    ShaderBlenderPropertyValue::Token {
      selected: 1,
      items: vec![ShaderBlenderToken {
        id: 0,
        label: String::from("NO_TESS")
      }]
    }
  );
  assert_eq!(
    read(&fixtures::class_id("Class", 7, &[9]))?.value,
    ShaderBlenderPropertyValue::ClassId {
      selected: 7,
      items: vec![9]
    }
  );

  Ok(())
}

#[test]
fn keeps_each_type_apart_so_a_writer_can_put_it_back() -> XrfResult {
  // The five types that hold a name differ only in their discriminant, which the writer must keep.
  for kind in [
    ShaderBlenderPropertyKind::Matrix,
    ShaderBlenderPropertyKind::Constant,
    ShaderBlenderPropertyKind::Texture,
    ShaderBlenderPropertyKind::Object,
    ShaderBlenderPropertyKind::Text,
  ] {
    let original: Vec<u8> = fixtures::text(kind, "Name", "$null");
    let property: ShaderBlenderProperty = read(&original)?;

    assert_eq!(property.value.kind(), kind);
    assert_eq!(write(&property)?, original);
  }

  Ok(())
}

#[test]
fn reads_a_fixed_field_up_to_its_terminator() -> XrfResult {
  // Bytes left after the terminator are not part of the value.
  let mut bytes: Vec<u8> = fixtures::raw_property(ShaderBlenderPropertyKind::Texture.raw(), "Name", b"lmap\0");

  bytes.extend_from_slice(&[b'x'; ShaderBlenderPropertyKind::TEXT_SIZE - 5]);

  assert_eq!(
    read(&bytes)?.value,
    ShaderBlenderPropertyValue::Texture(String::from("lmap"))
  );

  Ok(())
}

#[test]
fn refuses_a_fixed_field_that_does_not_terminate() -> XrfResult {
  let bytes: Vec<u8> = fixtures::raw_property(
    ShaderBlenderPropertyKind::Texture.raw(),
    "Name",
    &[b'x'; ShaderBlenderPropertyKind::TEXT_SIZE],
  );

  assert_eq!(
    read(&bytes).unwrap_err().to_string(),
    "Invalid error: Shader blender property value is not null terminated"
  );

  Ok(())
}

#[test]
fn refuses_a_value_too_long_for_its_fixed_field() {
  let property: ShaderBlenderProperty = ShaderBlenderProperty {
    name: String::from("Name"),
    value: ShaderBlenderPropertyValue::Texture("a".repeat(ShaderBlenderPropertyKind::TEXT_SIZE)),
  };

  assert!(write(&property).is_err());
}

#[test]
fn refuses_a_token_list_longer_than_its_chunk() -> XrfResult {
  // The count comes from the file, so it is checked against the remaining bytes before anything is reserved.
  let bytes: Vec<u8> = fixtures::raw_property(
    ShaderBlenderPropertyKind::Token.raw(),
    "Tessellation",
    &[0, 0, 0, 0, 0xff, 0xff, 0xff, 0x0f],
  );

  assert!(read(&bytes).is_err());

  Ok(())
}
