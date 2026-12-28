use xrf_error::XrfResult;

use crate::chunks::thm_extra_chunk::ThmExtraChunk;
use crate::chunks::thm_texture_param_chunk::ThmTextureParamChunk;
use crate::chunks::thm_thumbnail_chunk::ThmThumbnailChunk;
use crate::tests::fixtures;
use crate::thm_file::ThmFile;

fn rewrite(bytes: &[u8]) -> XrfResult<(ThmFile, Vec<u8>)> {
  let file: ThmFile = ThmFile::read_from_bytes(bytes.to_vec())?;
  let written: Vec<u8> = file.write_to_bytes()?;

  Ok((file, written))
}

#[test]
fn rewrites_a_descriptor_byte_for_byte() -> XrfResult {
  let original: Vec<u8> = fixtures::descriptor();
  let (file, written) = rewrite(&original)?;

  assert_eq!(
    file.used_bump_name(),
    Some(fixtures::BUMP_NAME),
    "Expect the sample to declare its bump, so the rewrite is judged on a file with something in every chunk"
  );
  assert_eq!(
    written, original,
    "Expect a descriptor read and written back to be the file it was"
  );

  Ok(())
}

#[test]
fn writes_the_chunks_in_whole_file_order() -> XrfResult {
  // `ETextureThumbnail::Save` does not write in numeric order: the thumbnail type, 0x0813, precedes the texture params,
  // 0x0812.
  let (_, written) = rewrite(&fixtures::descriptor())?;

  assert_eq!(fixtures::read_chunk_ids(&written), fixtures::WHOLE_FILE_ORDER.to_vec());

  Ok(())
}

#[test]
fn rewrites_a_descriptor_with_bytes_past_its_fields_byte_for_byte() -> XrfResult {
  let original: Vec<u8> = fixtures::descriptor_padded();
  let (_, written) = rewrite(&original)?;

  assert_eq!(written, original);

  Ok(())
}

#[test]
fn rewrites_a_descriptor_carrying_a_thumbnail_byte_for_byte() -> XrfResult {
  // The payload is a compressed stream that must be copied as it is, and the `CFS_CompressMark` on its id must survive.
  let payload: Vec<u8> = (0..=u8::MAX).collect();
  let original: Vec<u8> = fixtures::descriptor_with_thumbnail(&payload);
  let (file, written) = rewrite(&original)?;
  let thumbnail: ThmThumbnailChunk = file.thumbnail.expect("Expect the thumbnail chunk to be read");

  assert!(thumbnail.is_compressed, "Expect the compression mark to be recognised");
  assert_eq!(thumbnail.data, payload, "Expect the payload to be carried through");
  assert_eq!(written, original);

  Ok(())
}

#[test]
fn keeps_a_chunk_it_cannot_fold() -> XrfResult {
  // No corpus file carries one, but an edit must not drop another tool's chunk.
  const UNKNOWN_ID: u32 = 0x0820;

  let original: Vec<u8> = [fixtures::descriptor(), fixtures::raw_chunk(UNKNOWN_ID, b"kept")].concat();
  let (file, written) = rewrite(&original)?;

  assert_eq!(
    file.extra,
    vec![ThmExtraChunk {
      id: UNKNOWN_ID,
      data: b"kept".to_vec()
    }],
    "Expect an id the format has no name for to be kept as it was read"
  );
  assert_eq!(written, original);

  Ok(())
}

#[test]
fn keeps_a_second_copy_of_a_known_chunk() -> XrfResult {
  // The engine's `find_chunk` stops at the first match, so the field holds that copy and the second is kept as extra.
  let original: Vec<u8> = [
    fixtures::descriptor(),
    fixtures::raw_chunk(ThmFile::TEXTURE_TYPE_CHUNK_ID, &4_u32.to_le_bytes()),
  ]
  .concat();
  let (file, written) = rewrite(&original)?;

  assert!(
    file.texture_type().is_described_by_engine(),
    "Expect the first copy to be the one that fills the field"
  );
  assert_eq!(
    file.extra,
    vec![ThmExtraChunk {
      id: ThmFile::TEXTURE_TYPE_CHUNK_ID,
      data: 4_u32.to_le_bytes().to_vec()
    }],
    "Expect the second copy to be kept rather than to overwrite the first"
  );
  assert_eq!(written, original);

  Ok(())
}

#[test]
fn writes_nothing_for_an_absent_chunk() -> XrfResult {
  // The engine loads a descriptor that lacks chunks, so a rewrite must not add them.
  let original: Vec<u8> = fixtures::raw_chunk(ThmTextureParamChunk::CHUNK_ID, &[0; 32]);
  let (file, written) = rewrite(&original)?;

  assert_eq!(file.version, None);
  assert_eq!(file.bump, None);
  assert_eq!(fixtures::read_chunk_ids(&written), vec![ThmTextureParamChunk::CHUNK_ID]);
  assert_eq!(written, original);

  Ok(())
}
