//! Blenders written back, and their properties looked up.

use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

use crate::fixtures::ShaderBlenderFixture;
use crate::library::{ShaderBlender, ShaderBlenderClass, ShaderBlenderPropertyKind, ShaderBlenderPropertyValue};
use crate::tests::fixtures;

fn read(bytes: &[u8]) -> XrfResult<ShaderBlender> {
  ShaderBlender::read(&mut ChunkReader::from_bytes(bytes)?)
}

fn write(blender: &ShaderBlender) -> XrfResult<Vec<u8>> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  blender.write(&mut writer)?;

  Ok(writer.into_bytes())
}

#[test]
fn writes_a_blender_back_byte_for_byte() -> XrfResult {
  // Compared with bytes laid out by hand, so a field size wrong in both the reader and the writer still fails.
  let original: Vec<u8> = fixtures::model_blender("models\\model_aref", true, 128);

  assert_eq!(write(&read(&original)?)?, original);

  Ok(())
}

#[test]
fn writes_every_property_type_back_byte_for_byte() -> XrfResult {
  let original: Vec<u8> = fixtures::blender(
    b"LM_AREF ",
    "def_shaders\\def_aref",
    1,
    &[
      fixtures::marker("General"),
      fixtures::integer("Alpha ref", 200, 0, 255),
      fixtures::float("Height", 0.05, 0.0, 1.0),
      fixtures::boolean("Alpha-blend", true),
      fixtures::text(ShaderBlenderPropertyKind::Constant, "Constant", "$null"),
      fixtures::token("Tessellation", 1, &[(0, "NO_TESS"), (3, "TESS_PN+HM")]),
      fixtures::class_id("Class", 7, &[7, 9]),
    ],
  );

  assert_eq!(write(&read(&original)?)?, original);

  Ok(())
}

#[test]
fn reads_the_knobs_a_class_declares_by_name() {
  let blender: ShaderBlender = ShaderBlenderFixture::model("models\\model_aref")
    .with_alpha_channel(true)
    .with_alpha_reference(128)
    .blender;

  assert_eq!(blender.boolean("Use alpha-channel"), Some(true));
  assert_eq!(blender.integer("Alpha ref"), Some(128));
  assert!(!blender.is_strict_sorting());
  // A property read as the wrong type is `None`, not converted.
  assert_eq!(blender.integer("Use alpha-channel"), None);
  assert_eq!(blender.boolean("Alpha ref"), None);
  assert_eq!(blender.boolean("Nothing writes this"), None);
}

#[test]
fn reads_the_base_texture_through_the_slot_its_spelling_names() {
  let textures: Vec<String> = (0..9).map(|slot| format!("texture_{slot}")).collect();
  let base = |declared: &str| {
    let mut blender: ShaderBlender = ShaderBlenderFixture::model("models\\model").blender;

    blender
      .properties
      .iter_mut()
      .find(|property| property.name == ShaderBlender::TEXTURE_NAME_PROPERTY)
      .expect("every class writes a base texture")
      .value = ShaderBlenderPropertyValue::Texture(String::from(declared));

    blender.base_texture(&textures).map(str::to_owned)
  };

  assert_eq!(base("$base0").as_deref(), Some("texture_0"));
  assert_eq!(base("$base7").as_deref(), Some("texture_7"));
  // `ParseName` knows exactly eight slot names; anything else starting with `$base` is a texture.
  assert_eq!(base("$base8").as_deref(), Some("$base8"));
  assert_eq!(base("$base01").as_deref(), Some("$base01"));
  assert_eq!(base("$base+1").as_deref(), Some("$base+1"));
  assert_eq!(base("$null"), None);
  assert_eq!(base(""), None);
  assert_eq!(base("trees\\trees_bark").as_deref(), Some("trees\\trees_bark"));
  assert_eq!(
    ShaderBlenderFixture::model("models\\model").blender.base_texture(&[]),
    None
  );
}

#[test]
fn tells_the_lightmapped_classes_as_the_sdks_renderer_builds_them() {
  let lightmapped: Vec<String> = [
    ShaderBlenderClass::DEFAULT,
    ShaderBlenderClass::DEFAULT_AREF,
    ShaderBlenderClass::VERT,
    ShaderBlenderClass::VERT_AREF,
    ShaderBlenderClass::LM_BMM_D,
    ShaderBlenderClass::LA_EM_B,
    ShaderBlenderClass::LM_EB_B,
    ShaderBlenderClass::BMM_D,
    ShaderBlenderClass::BMM_D_OLD,
    ShaderBlenderClass::MODEL,
    ShaderBlenderClass::MODEL_EB_B,
    ShaderBlenderClass::DETAIL,
    ShaderBlenderClass::TREE,
    ShaderBlenderClass::PARTICLE,
  ]
  .into_iter()
  .filter(|class| class.can_be_lightmapped())
  .map(ShaderBlenderClass::tag)
  .collect();

  // The SDK's renderer creates no blender for `LmBmmD` or `BmmD`.
  assert_eq!(lightmapped, ["LM", "LM_AREF", "LaEmB", "LmEbB", "BmmDold"]);
}

#[test]
fn refuses_a_name_too_long_for_its_fixed_field() -> XrfResult {
  let mut blender: ShaderBlender = read(&fixtures::model_blender("models\\model", false, 32))?;

  blender.name = "m".repeat(ShaderBlender::NAME_SIZE);

  assert!(
    write(&blender).is_err(),
    "expect a name with no room for its terminator"
  );

  Ok(())
}
