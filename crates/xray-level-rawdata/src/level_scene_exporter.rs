use std::borrow::Borrow;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xray_chunk::ChunkWriter;
use xray_editable_level::{
  EditableFogVolumeObject, EditableLevelGuid, EditableLevelScene, EditableObjectPart, EditableParticleObject,
  EditableSoundEnvironmentObject, EditableSoundSourceObject, EditableSpawnPointObject, EditableToolObject,
  EditableToolObjects, EditableWallmarkTool, EditableWayObject,
};
use xray_level::{
  LevelEnvModFile, LevelFogVolFile, LevelGameFile, LevelPsStaticFile, LevelSndEnvFile, LevelSndStaticFile,
  LevelWallmarksFile,
};
use xray_spawn::{AlifeObject, LevelSpawnFile, LevelSpawnObject};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedBatch, format_path};

use crate::build::level_exported_file::LevelExportedFile;
use crate::build::level_exported_previous::LevelExportedPrevious;
use crate::entities::level_entity_conversion::LevelEntityConversion;
use crate::entities::level_entity_export::LevelEntityExport;
use crate::parts::level_fog_volume_conversion::LevelFogVolumeConversion;
use crate::parts::level_particle_conversion::LevelParticleConversion;
use crate::parts::level_sound_environment_conversion::LevelSoundEnvironmentConversion;
use crate::parts::level_sound_source_conversion::LevelSoundSourceConversion;
use crate::parts::level_spawn_point_conversion::LevelSpawnPointConversion;
use crate::parts::level_wallmark_conversion::LevelWallmarkConversion;
use crate::parts::level_way_conversion::LevelWayConversion;

/// Exports a scene's parts into the level files the Build writes without a compiler (`SceneBuilder::BuildGame`,
/// `BuildWallmarks`), and into `level.snd_env`, whose export the SDK leaves commented out.
pub struct LevelSceneExporter;

impl LevelSceneExporter {
  /// Every file [`Self::export`] can write, sorted by name.
  pub const FILE_NAMES: [&'static str; 9] = [
    LevelEnvModFile::FILE_NAME,
    LevelFogVolFile::FILE_NAME,
    LevelGameFile::FILE_NAME,
    LevelPsStaticFile::FILE_NAME,
    LevelSndEnvFile::FILE_NAME,
    LevelSndStaticFile::FILE_NAME,
    LevelEntityConversion::SPAWN_FILE_NAME,
    LevelWallmarksFile::FILE_NAME,
    LevelEntityConversion::RESPAWN_FILE_NAME,
  ];

  /// Exports the scene's files, by name:
  ///
  /// - `level.game`, `level.env_mod` and `level.fog_vol` always, empty where the scene has nothing for them;
  /// - `level.spawn` and `level_rs.spawn` where entities go there, `level.spawn` opening with `built`, the entities a
  ///   build cut from the geometry ([`LevelBuildExport::entities`](crate::LevelBuildExport::entities));
  /// - `level.ps_static`, `level.snd_static` and `level.snd_env` where the scene has a particle, sound or sound
  ///   environment;
  /// - `level.wallmarks` where the wall mark tool exports a slot.
  ///
  /// # Errors
  ///
  /// Returns an error when the scene's GUID or a tool's part does not read, or a conversion refuses a part.
  pub fn export(scene: &EditableLevelScene, built: &[AlifeObject]) -> XrfResult<BTreeMap<&'static str, Vec<u8>>> {
    let guid: EditableLevelGuid = scene.level.get_guid()?;
    let mut files: BTreeMap<&'static str, Vec<u8>> = BTreeMap::new();
    let spawn: EditableObjectPart<EditableSpawnPointObject> = Self::get_part(scene, guid)?;

    files.insert(
      LevelGameFile::FILE_NAME,
      Self::encode(|writer| {
        LevelGameFile {
          rpoints: LevelSpawnPointConversion::export_respawn_points(&spawn),
          ways: LevelWayConversion::export(&Self::get_part::<EditableWayObject>(scene, guid)?)?,
        }
        .write(writer)
      })?,
    );
    files.insert(
      LevelEnvModFile::FILE_NAME,
      Self::encode(|writer| LevelSpawnPointConversion::export_environment_modifiers(&spawn).write(writer))?,
    );

    let entities: LevelEntityExport = LevelEntityConversion::export(&spawn)?;
    let spawn_list: Option<LevelSpawnFile> = Self::prepend_built(built, entities.spawn)?;

    for (name, list) in [
      (LevelEntityConversion::SPAWN_FILE_NAME, spawn_list),
      (LevelEntityConversion::RESPAWN_FILE_NAME, entities.respawn),
    ] {
      if let Some(list) = list {
        files.insert(name, Self::encode(|writer| list.write(writer))?);
      }
    }

    let fog: LevelFogVolFile =
      LevelFogVolumeConversion::export(&Self::get_part::<EditableFogVolumeObject>(scene, guid)?)?;

    files.insert(LevelFogVolFile::FILE_NAME, Self::encode(|writer| fog.write(writer))?);

    if let Some(file) = LevelParticleConversion::export(&Self::get_part::<EditableParticleObject>(scene, guid)?) {
      files.insert(LevelPsStaticFile::FILE_NAME, Self::encode(|writer| file.write(writer))?);
    }

    if let Some(file) = LevelSoundSourceConversion::export(&Self::get_part::<EditableSoundSourceObject>(scene, guid)?) {
      files.insert(
        LevelSndStaticFile::FILE_NAME,
        Self::encode(|writer| file.write(writer))?,
      );
    }

    if let Some(file) =
      LevelSoundEnvironmentConversion::export(&Self::get_part::<EditableSoundEnvironmentObject>(scene, guid)?)?
    {
      files.insert(LevelSndEnvFile::FILE_NAME, Self::encode(|writer| file.write(writer))?);
    }

    if let Some(tool) = scene.get_tool(EditableWallmarkTool::TOOL_NAME) {
      let file: LevelWallmarksFile =
        LevelWallmarkConversion::export(&EditableWallmarkTool::read_from_scene_tool(tool)?);

      if !file.slots.is_empty() {
        files.insert(
          LevelWallmarksFile::FILE_NAME,
          Self::encode(|writer| file.write(writer))?,
        );
      }
    }

    Ok(files)
  }

  /// Writes an export's files into a level directory together, and returns what each replaced.
  ///
  /// It replaces existing files without asking and removes none; check
  /// [`LevelBuildRequest::get_outputs`](crate::LevelBuildRequest::get_outputs) first.
  ///
  /// # Errors
  ///
  /// Returns an error, with no file changed, when an existing file does not read or a new one cannot be staged, and
  /// also when a staged file cannot be put in place.
  pub fn write_to_directory<K: Borrow<str> + Ord>(
    files: &BTreeMap<K, Vec<u8>>,
    directory: &Path,
  ) -> XrfResult<Vec<LevelExportedFile>> {
    let batch: StagedBatch = StagedBatch::default();
    let mut written: Vec<LevelExportedFile> = Vec::with_capacity(files.len());

    for (name, bytes) in files {
      let name: &str = name.borrow();
      let path: PathBuf = directory.join(name);
      let previous: LevelExportedPrevious = match xrf_fs::read(&path) {
        Ok(existing) if existing == *bytes => LevelExportedPrevious::Same,
        Ok(_) => LevelExportedPrevious::Changed,
        Err(error) if error.kind() == ErrorKind::NotFound => LevelExportedPrevious::New,
        Err(error) => {
          return Err(XrfError::io(
            format!("{} was not read: {error}", format_path(&path)),
            error.kind(),
          ));
        }
      };

      batch.stage_creating_directories(&path, bytes)?;
      written.push(LevelExportedFile {
        name: name.to_owned(),
        size: bytes.len(),
        previous,
      });
    }

    batch.publish()?;

    Ok(written)
  }

  /// Returns the scene's part of tool `O` as the editor holds it once loaded: the groups' members of its class, then
  /// its own objects, or an empty part where the scene has no such tool.
  pub(crate) fn get_part<O: EditableToolObject>(
    scene: &EditableLevelScene,
    guid: EditableLevelGuid,
  ) -> XrfResult<EditableObjectPart<O>> {
    Ok(EditableToolObjects::<O>::read(scene, guid)?.into_part())
  }

  /// Puts `built` before the entities of `list` and renumbers them all, or returns `None` when both are empty.
  fn prepend_built(built: &[AlifeObject], list: Option<LevelSpawnFile>) -> XrfResult<Option<LevelSpawnFile>> {
    if built.is_empty() {
      return Ok(list);
    }

    let mut objects: Vec<LevelSpawnObject> = built
      .iter()
      .zip(0u32..)
      .map(|(entity, id)| LevelSpawnObject::from_alife_object(id, entity))
      .collect::<XrfResult<_>>()?;

    for (mut object, id) in list
      .map(|list| list.objects)
      .unwrap_or_default()
      .into_iter()
      .zip(u32::try_from(objects.len()).unwrap_or(u32::MAX)..)
    {
      object.id = id;
      objects.push(object);
    }

    Ok(Some(LevelSpawnFile { objects }))
  }

  /// Returns the bytes `write` puts into a new chunk writer.
  fn encode(write: impl FnOnce(&mut ChunkWriter) -> XrfResult) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    write(&mut writer)?;

    Ok(writer.buffer)
  }
}
