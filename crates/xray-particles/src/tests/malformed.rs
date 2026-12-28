//! Malformed libraries return an error and never panic. Input bytes are built by hand, independent of the writers.

use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_error::{XrfError, XrfResult};

use crate::data::effect::particle_effect::ParticleEffect;
use crate::data::group::particle_group::ParticleGroup;
use crate::particles_file::ParticlesFile;

fn chunk(id: u32, payload: &[u8]) -> Vec<u8> {
  [&id.to_le_bytes()[..], &(payload.len() as u32).to_le_bytes(), payload].concat()
}

fn effect_required_chunks() -> Vec<Vec<u8>> {
  vec![
    chunk(ParticleEffect::VERSION_CHUNK_ID, &1u16.to_le_bytes()),
    chunk(ParticleEffect::NAME_CHUNK_ID, b"fx\0"),
    chunk(ParticleEffect::MAX_PARTICLES_CHUNK_ID, &16u32.to_le_bytes()),
    chunk(ParticleEffect::ACTION_LIST_CHUNK_ID, &0u32.to_le_bytes()),
    chunk(ParticleEffect::FLAGS_CHUNK_ID, &0u32.to_le_bytes()),
    chunk(ParticleEffect::SPRITE_CHUNK_ID, b"shader\0texture\0"),
  ]
}

fn read_effect(chunks: &[Vec<u8>]) -> XrfResult<ParticleEffect> {
  ParticleEffect::read(&mut ChunkReader::from_vec(chunks.concat())?)
}

/// Holds every chunk a group requires, then the effects and time limit the engine always writes.
fn group_required_chunks() -> Vec<Vec<u8>> {
  vec![
    chunk(ParticleGroup::VERSION_CHUNK_ID, &3u16.to_le_bytes()),
    chunk(ParticleGroup::NAME_CHUNK_ID, b"group\0"),
    chunk(ParticleGroup::FLAGS_CHUNK_ID, &0u32.to_le_bytes()),
    chunk(ParticleGroup::EFFECTS_CHUNK_ID, &0u32.to_le_bytes()),
    chunk(ParticleGroup::TIME_LIMIT_CHUNK_ID, &0f32.to_le_bytes()),
  ]
}

fn read_group(chunks: &[Vec<u8>]) -> XrfResult<ParticleGroup> {
  ParticleGroup::read(&mut ChunkReader::from_vec(chunks.concat())?)
}

fn assert_parsing_error_naming<R: std::fmt::Debug>(result: XrfResult<R>, name: &str) {
  match result {
    Err(XrfError::Invalid { message }) => assert!(message.contains(name), "'{message}' should name {name}"),
    other => panic!("expected a parsing error naming {name}, got {other:?}"),
  }
}

#[test]
fn reads_an_effect_without_its_optional_chunks() -> XrfResult {
  let effect: ParticleEffect = read_effect(&effect_required_chunks())?;

  assert_eq!(effect.name, "fx");
  assert_eq!(effect.frame, None);
  assert_eq!(effect.description, None);

  Ok(())
}

#[test]
fn reads_an_effect_that_draws_no_sprite() -> XrfResult {
  // `CPEDef::Load` reads the sprite only under `dfSprite`; some modded effects have neither.
  let mut chunks: Vec<Vec<u8>> = effect_required_chunks();

  chunks.pop();

  assert_eq!(read_effect(&chunks)?.sprite, None);

  Ok(())
}

#[test]
fn refuses_an_effect_of_a_version_the_engine_does_not_read() {
  let mut chunks: Vec<Vec<u8>> = effect_required_chunks();

  chunks[0] = chunk(ParticleEffect::VERSION_CHUNK_ID, &2u16.to_le_bytes());

  assert_parsing_error_naming(read_effect(&chunks), "version 2");
}

#[test]
fn refuses_an_effect_missing_a_required_chunk() {
  let mut chunks: Vec<Vec<u8>> = effect_required_chunks();

  chunks.remove(0);

  assert_parsing_error_naming(read_effect(&chunks), "version");
}

/// Editor data is left out: any bytes of it read, so none are malformed.
#[test]
fn refuses_an_effect_whose_optional_chunks_are_malformed() {
  let malformed: [(u32, &str, Vec<u8>); 6] = [
    (ParticleEffect::FRAME_CHUNK_ID, "frame", vec![0; 3]),
    (ParticleEffect::TIME_LIMIT_CHUNK_ID, "time_limit", vec![0; 2]),
    (ParticleEffect::COLLISION_CHUNK_ID, "collision", vec![0; 1]),
    (ParticleEffect::VELOCITY_SCALE_CHUNK_ID, "velocity_scale", vec![0; 5]),
    (ParticleEffect::DESCRIPTION_CHUNK_ID, "description", b"creator".to_vec()),
    (ParticleEffect::ROTATION_CHUNK_ID, "rotation", vec![0; 5]),
  ];

  for (id, name, payload) in malformed {
    let mut chunks: Vec<Vec<u8>> = effect_required_chunks();

    chunks.push(chunk(id, &payload));

    assert_parsing_error_naming(read_effect(&chunks), name);
  }
}

#[test]
fn refuses_a_frame_chunk_with_bytes_left_over() {
  let mut chunks: Vec<Vec<u8>> = effect_required_chunks();

  // A whole frame is 28 bytes, so this has one byte too many.
  chunks.push(chunk(ParticleEffect::FRAME_CHUNK_ID, &[0; 29]));

  assert_parsing_error_naming(read_effect(&chunks), "frame");
}

#[test]
fn reads_a_group_without_its_optional_chunks() -> XrfResult {
  let group: ParticleGroup = read_group(&group_required_chunks())?;

  assert_eq!(group.name, "group");
  assert_eq!(group.description, None);
  assert_eq!(group.effects_old, None);

  Ok(())
}

#[test]
fn reads_a_group_without_effects_or_a_time_limit_as_the_engine_does() -> XrfResult {
  // Missing effects read as none, and a missing limit as zero, which plays to the latest `time_1`.
  let group: ParticleGroup = read_group(&group_required_chunks()[..3])?;

  assert!(group.effects.is_empty());
  assert_eq!(group.time_limit, 0.0);

  Ok(())
}

#[test]
fn refuses_a_group_of_a_version_the_engine_does_not_read() {
  let mut chunks: Vec<Vec<u8>> = group_required_chunks();

  chunks[0] = chunk(ParticleGroup::VERSION_CHUNK_ID, &2u16.to_le_bytes());

  assert_parsing_error_naming(read_group(&chunks), "version 2");
}

#[test]
fn writes_a_groups_old_effects_where_the_engine_reads_them() -> XrfResult {
  // Shadow of Chernobyl reads chunk 7 when chunk 4 is absent. Under the description's id, a reader would take the old
  // effects for a description and fail.
  let old_effect: Vec<u8> = [
    b"fx\0".as_slice(),
    b"\0",
    &0f32.to_le_bytes(),
    &1f32.to_le_bytes(),
    &0u32.to_le_bytes(),
  ]
  .concat();
  let mut chunks: Vec<Vec<u8>> = group_required_chunks();

  chunks.push(chunk(
    ParticleGroup::EFFECTS2_CHUNK_ID,
    &[&1u32.to_le_bytes()[..], &old_effect].concat(),
  ));

  let group: ParticleGroup = read_group(&chunks)?;
  let mut writer: ChunkWriter = ChunkWriter::new();

  group.write(&mut writer)?;

  let bytes: Vec<u8> = writer.flush_chunk_into_buffer(0)?;
  let written: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_bytes(&bytes)?
    .read_child_by_index(0)?
    .read_children()?;

  assert!(written.iter().any(|it| it.id == ParticleGroup::EFFECTS2_CHUNK_ID));
  assert!(!written.iter().any(|it| it.id == ParticleGroup::DESCRIPTION_CHUNK_ID));
  assert_eq!(
    ParticleGroup::read(&mut ChunkReader::from_bytes(&bytes)?.read_child_by_index(0)?)?.effects_old,
    group.effects_old
  );

  Ok(())
}

#[test]
fn refuses_a_group_whose_optional_chunks_are_malformed() {
  for (id, name) in [
    (ParticleGroup::DESCRIPTION_CHUNK_ID, "description"),
    (ParticleGroup::EFFECTS2_CHUNK_ID, "old effects"),
  ] {
    let mut chunks: Vec<Vec<u8>> = group_required_chunks();

    chunks.push(chunk(id, &[1, 0, 0, 0]));

    assert_parsing_error_naming(read_group(&chunks), name);
  }
}

#[test]
fn refuses_a_library_holding_an_empty_effect() {
  let library: Vec<u8> = [chunk(1, &1u16.to_le_bytes()), chunk(3, &chunk(0, &[])), chunk(4, &[])].concat();

  assert_parsing_error_naming(ParticlesFile::read_from_bytes(library), "version");
}

#[test]
fn reads_a_library_without_effects_or_groups_as_the_engine_does() -> XrfResult {
  // `CPSLibrary::Load` treats each list as optional.
  let library: ParticlesFile = ParticlesFile::read_from_bytes(chunk(1, &1u16.to_le_bytes()))?;

  assert!(library.effects.effects.is_empty());
  assert!(library.groups.groups.is_empty());

  Ok(())
}

#[test]
fn refuses_a_library_root_chunk_a_rewrite_would_drop() {
  let library: Vec<u8> = [
    chunk(1, &1u16.to_le_bytes()),
    chunk(3, &[]),
    chunk(4, &[]),
    chunk(9, &[0]),
  ]
  .concat();

  assert_parsing_error_naming(ParticlesFile::read_from_bytes(library), "chunk 9");
}

#[test]
fn refuses_a_library_header_with_bytes_left_over() {
  let library: Vec<u8> = [chunk(1, &[1, 0, 0]), chunk(3, &[]), chunk(4, &[])].concat();

  assert!(matches!(
    ParticlesFile::read_from_bytes(library),
    Err(XrfError::Invalid { message }) if message.starts_with("Chunk is not ended")
  ));
}
