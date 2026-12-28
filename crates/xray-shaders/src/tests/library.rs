//! Libraries read from bytes laid out by hand.

use xray_chunk::ChunkReader;
use xrf_error::XrfResult;

use crate::library::{ShaderBlender, ShaderBlenderClass, ShaderBlenderPropertyValue, ShaderLibraryFile};
use crate::tests::fixtures;

fn read(bytes: &[u8]) -> XrfResult<ShaderLibraryFile> {
  ShaderLibraryFile::read_from_chunk(&mut ChunkReader::from_bytes(bytes)?)
}

fn library_of_chunks(chunks: &[(u32, &str)]) -> Vec<u8> {
  let children: Vec<u8> = chunks
    .iter()
    .flat_map(|(id, name)| fixtures::raw_chunk(*id, &fixtures::model_blender(name, false, 32)))
    .collect();

  fixtures::raw_chunk(ShaderLibraryFile::BLENDERS_CHUNK_ID, &children)
}

#[test]
fn reads_every_blender_of_a_library_by_name() -> XrfResult {
  let library: ShaderLibraryFile = read(&fixtures::library(&[
    fixtures::model_blender("models\\model", false, 32),
    fixtures::model_blender("models\\model_aref", true, 128),
  ]))?;

  assert_eq!(library.blenders_count(), 2);
  assert_eq!(library.blenders().count(), 2);
  assert!(library.contains_blender("models\\model"));
  assert!(!library.contains_blender("models\\missing"));
  assert!(library.find_blender("models\\missing").is_none());

  Ok(())
}

#[test]
fn reads_the_description_of_a_blender_as_the_engine_struct_lays_it_out() -> XrfResult {
  // The only test that fails when the description size, the class's byte order or a field size is wrong in both the
  // reader and the writer.
  let library: ShaderLibraryFile = read(&fixtures::library(&[fixtures::model_blender(
    "models\\model_aref",
    true,
    128,
  )]))?;
  let blender: &ShaderBlender = library.find_blender("models\\model_aref").expect("blender is read");

  assert_eq!(blender.class, ShaderBlenderClass::MODEL);
  assert_eq!(blender.name, "models\\model_aref");
  assert_eq!(blender.computer, fixtures::COMPUTER);
  assert_eq!(blender.time, 0);
  assert_eq!(blender.version, 2);
  assert_eq!(ShaderBlender::DESCRIPTION_SIZE, fixtures::DESCRIPTION_SIZE);

  Ok(())
}

#[test]
fn reads_every_property_of_a_blender_in_the_order_the_class_wrote_them() -> XrfResult {
  let library: ShaderLibraryFile = read(&fixtures::library(&[fixtures::model_blender(
    "models\\model_aref",
    true,
    128,
  )]))?;
  let blender: &ShaderBlender = library.find_blender("models\\model_aref").expect("blender is read");

  assert_eq!(
    blender.properties.iter().map(|it| it.name.as_str()).collect::<Vec<_>>(),
    [
      "General",
      "Priority",
      "Strict sorting",
      "Base Texture",
      "Name",
      "Transform",
      "Use alpha-channel",
      "Alpha ref",
      "Tessellation"
    ]
  );
  assert_eq!(blender.boolean("Use alpha-channel"), Some(true));
  assert_eq!(blender.integer("Alpha ref"), Some(128));
  assert_eq!(blender.integer(ShaderBlender::PRIORITY_PROPERTY), Some(1));
  assert!(!blender.is_strict_sorting());
  assert_eq!(
    blender.find_property("Name").map(|it| &it.value),
    Some(&ShaderBlenderPropertyValue::Texture(String::from("$base0")))
  );

  Ok(())
}

#[test]
fn refuses_a_library_defining_one_name_twice() -> XrfResult {
  // The engine refuses it with `R_ASSERT2`. Accepted here, a surface's blender would depend on the reading order.
  let bytes: Vec<u8> = fixtures::library(&[
    fixtures::model_blender("models\\model", false, 32),
    fixtures::model_blender("models\\model", true, 128),
  ]);

  assert_eq!(
    read(&bytes).unwrap_err().to_string(),
    "Invalid error: Shader library contains duplicate blender 'models\\model'"
  );

  Ok(())
}

#[test]
fn reads_blender_chunks_by_id_whatever_order_the_file_holds_them_in() -> XrfResult {
  // The engine opens chunks by ID, so their order in the file does not matter.
  let library: ShaderLibraryFile = read(&library_of_chunks(&[(1, "models\\second"), (0, "models\\first")]))?;

  assert!(library.contains_blender("models\\first"));
  assert!(library.contains_blender("models\\second"));

  Ok(())
}

#[test]
fn refuses_a_blender_chunk_the_engine_never_reaches() -> XrfResult {
  // The engine stops at the first missing ID and finds only the first chunk of a repeated one, so no surface resolves
  // to either blender.
  assert_eq!(
    read(&library_of_chunks(&[(0, "models\\first"), (2, "models\\third")]))
      .unwrap_err()
      .to_string(),
    "Invalid error: Shader library has no blender chunk 1, so the engine never loads chunk 2"
  );
  assert_eq!(
    read(&library_of_chunks(&[(0, "models\\first"), (0, "models\\again")]))
      .unwrap_err()
      .to_string(),
    "Invalid error: Shader library repeats blender chunk 0, which the engine never loads"
  );

  Ok(())
}

#[test]
fn refuses_a_library_with_no_blender_chunk() -> XrfResult {
  // Only the shader script list, chunk 3, without a blenders chunk.
  assert!(read(&fixtures::raw_chunk(3, &[0; 4])).is_err());

  Ok(())
}

#[test]
fn refuses_a_blender_carrying_a_property_type_the_engine_never_writes() -> XrfResult {
  // `xrPID_MARKER_TEMPLATE`, which nothing writes: its size is unknown, so nothing after it could be read.
  let bytes: Vec<u8> = fixtures::library(&[fixtures::blender(
    b"MODEL   ",
    "models\\model",
    2,
    &[
      fixtures::marker("General"),
      fixtures::raw_property(11, "Template", &[]),
      fixtures::boolean("Strict sorting", false),
    ],
  )]);

  assert!(
    read(&bytes).is_err(),
    "expect an unknown property type to fail the library"
  );

  Ok(())
}

#[test]
fn refuses_a_blender_whose_description_is_cut_short() -> XrfResult {
  let mut description: Vec<u8> = fixtures::description(b"MODEL   ", "models\\model", 2);

  description.truncate(fixtures::DESCRIPTION_SIZE - 1);

  assert!(read(&fixtures::library(&[description])).is_err());

  Ok(())
}

#[test]
fn refuses_a_blender_whose_name_field_does_not_terminate() -> XrfResult {
  // Arbitrary bytes read as a blender until a field has no terminator, where the read must fail.
  let bytes: Vec<u8> = fixtures::library(&[vec![b'a'; fixtures::DESCRIPTION_SIZE]]);

  assert_eq!(
    read(&bytes).unwrap_err().to_string(),
    "Invalid error: Shader blender name is not null terminated"
  );

  Ok(())
}
