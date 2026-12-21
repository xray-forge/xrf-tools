use std::path::{Path, PathBuf};

use xrf_editable_level::{EditableLevelFile, EditableLevelScene};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{HostDestination, HostLinkPolicy, HostRelativePath, StagedBatch, WrittenFiles, format_path};
use xrf_job::parallel::prelude::*;
use xrf_object_rawdata::ObjectProvenance;

use crate::provenance::level_scene_provenance::LevelSceneProvenance;
use crate::scene::level_rawdata_file::LevelRawdataFile;
use crate::scene::level_scene_library_file::LevelSceneLibraryFile;
use crate::scene::level_scene_library_paths::LevelSceneLibraryPaths;
use crate::scene::level_scene_object_file::LevelSceneObjectFile;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;
use crate::scene::level_scene_texture_write::LevelSceneTextureWrite;
use crate::scene::level_scene_write::LevelSceneWrite;

/// A decompiled level: its scene, the provenance written beside it, the objects it places, and the textures they need.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelSceneDecompile {
  pub scene: EditableLevelScene,
  pub provenance: LevelSceneProvenance,
  pub objects: Vec<LevelSceneObjectFile>,
  /// The library objects it places by reference, copied beside the objects.
  pub library: Vec<LevelSceneLibraryFile>,
  pub textures: Vec<LevelSceneTextureFile>,
}

impl LevelSceneDecompile {
  /// The directories of a rawdata tree the SDK's `fs.ltx` puts scenes, objects and game textures in, the last where a
  /// tree holds them too.
  const LEVELS_DIRECTORY: &'static str = "levels";
  const OBJECTS_DIRECTORY: &'static str = "objects";
  const TEXTURES_DIRECTORY: &'static str = "textures";

  /// Every file of a rawdata tree the decompile gives, as [`Self::write_to_path`] writes them to `levels/<name>.level`,
  /// `objects` and `textures`, held in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when a name from data leaves its directory, or a file does not write.
  pub fn into_rawdata_files(self) -> XrfResult<Vec<LevelRawdataFile>> {
    let file = |path: PathBuf, bytes: Vec<u8>| LevelRawdataFile { path, bytes };
    let level: PathBuf =
      Path::new(Self::LEVELS_DIRECTORY).join(format!("{}.{}", self.provenance.level, EditableLevelFile::EXTENSION));
    let objects: &Path = Path::new(Self::OBJECTS_DIRECTORY);
    let mut files: Vec<LevelRawdataFile> = vec![
      file(
        LevelSceneProvenance::sidecar_path(&level),
        self.provenance.to_json()?.into_bytes(),
      ),
      file(level.clone(), self.scene.level.write_to_bytes()?),
    ];

    for (path, part) in self
      .scene
      .get_part_paths(&level)?
      .into_iter()
      .zip(self.scene.tools.iter().flat_map(|tool| &tool.parts))
    {
      files.push(file(path, part.write_to_bytes()?));
    }

    for object in &self.objects {
      let path: PathBuf = object.get_path(objects)?;

      files.push(file(
        ObjectProvenance::sidecar_path(&path),
        object.provenance.to_json()?.into_bytes(),
      ));
      files.push(file(path, object.object.write_to_bytes()?));
    }

    for copy in self.library {
      let LevelSceneLibraryPaths { object, thumbnail } = copy.get_paths(objects)?;

      files.push(file(object, copy.object));
      files.extend(copy.thumbnail.map(|bytes| file(thumbnail, bytes)));
    }

    for texture in self.textures {
      files.push(file(
        texture.get_path(Path::new(Self::TEXTURES_DIRECTORY))?,
        texture.bytes,
      ));
    }

    Ok(files)
  }

  /// What a write would replace of the textures the objects need, under `textures_root`, found in any case; a library
  /// object's own texture the root holds is kept, so replaces nothing.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a texture's name names no file below the root.
  pub fn get_existing_texture_paths(&self, textures_root: &Path) -> XrfResult<Vec<PathBuf>> {
    let written: Vec<PathBuf> = self
      .get_written_textures(textures_root)?
      .into_iter()
      .map(|written| written.path)
      .collect();

    Ok(
      Self::find_held(textures_root, &written)?
        .into_iter()
        .flatten()
        .collect(),
    )
  }

  /// Each of `paths`, which lie below `root`, as the file system holds it there in any case, as the game and Windows
  /// match names; none where it is not there.
  fn find_held(root: &Path, paths: &[PathBuf]) -> XrfResult<Vec<Option<PathBuf>>> {
    let mut outputs: WrittenFiles = WrittenFiles::new(root);

    for path in paths {
      let below: &Path = path.strip_prefix(root).map_err(|_| {
        XrfError::invalid(format!(
          "{} does not lie below {}",
          format_path(path),
          format_path(root)
        ))
      })?;

      outputs = outputs.with_file(&below.to_string_lossy());
    }

    outputs.find_each()
  }

  /// The textures a write puts under `textures_root`: all but a library object's own the root
  /// already holds.
  fn get_written_textures(&self, textures_root: &Path) -> XrfResult<Vec<LevelSceneTextureWrite<'_>>> {
    let mut written: Vec<LevelSceneTextureWrite<'_>> = Vec::new();

    for texture in &self.textures {
      let path: PathBuf = texture.get_path(textures_root)?;

      if !texture.is_held_at(&path) {
        written.push(LevelSceneTextureWrite { texture, path });
      }
    }

    Ok(written)
  }

  /// What a write would replace of the objects the scene places, under `objects_root`, and their sidecars, found in any
  /// case; a library copy that would write a file's own bytes again replaces nothing, as where the objects root is the
  /// library's.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when an object's reference names no file below the root.
  pub fn get_existing_object_paths(&self, objects_root: &Path) -> XrfResult<Vec<PathBuf>> {
    let mut written: Vec<(PathBuf, Option<&[u8]>)> = Vec::new();

    for path in self.get_written_object_paths(objects_root)? {
      written.push((path, None));
    }

    for file in &self.library {
      let paths: LevelSceneLibraryPaths = file.get_paths(objects_root)?;

      written.push((paths.object, Some(file.object.as_slice())));
      written.push((paths.thumbnail, file.thumbnail.as_deref()));
    }

    let paths: Vec<PathBuf> = written.iter().map(|(path, _)| path.clone()).collect();

    Ok(
      Self::find_held(objects_root, &paths)?
        .into_iter()
        .zip(written)
        .filter_map(|(held, (_, bytes))| {
          held.filter(|held| !bytes.is_some_and(|bytes| Self::is_same_file(held, bytes)))
        })
        .collect(),
    )
  }

  /// Whether the file at `path` holds `bytes`.
  fn is_same_file(path: &Path, bytes: &[u8]) -> bool {
    xrf_fs::read(path).is_ok_and(|held| held == bytes)
  }

  /// What a write to `level_path` writes of the scene: its main file, its sidecar and each of its parts.
  ///
  /// # Errors
  ///
  /// As [`EditableLevelScene::get_part_paths`].
  pub fn get_written_scene_paths(&self, level_path: &Path) -> XrfResult<Vec<PathBuf>> {
    Ok(
      [level_path.to_path_buf(), LevelSceneProvenance::sidecar_path(level_path)]
        .into_iter()
        .chain(self.scene.get_part_paths(level_path)?)
        .collect(),
    )
  }

  /// What a write writes of the level's own objects under `objects_root`: each object's sidecar, then the object.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when an object's reference names no file below the root.
  pub fn get_written_object_paths(&self, objects_root: &Path) -> XrfResult<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = Vec::new();

    for object in &self.objects {
      let path: PathBuf = object.get_path(objects_root)?;

      paths.push(ObjectProvenance::sidecar_path(&path));
      paths.push(path);
    }

    Ok(paths)
  }

  /// [`Self::write_to_path_with`], following any link below the roots as the filesystem resolves it.
  ///
  /// # Errors
  ///
  /// As [`Self::write_to_path_with`].
  pub fn write_to_path(&self, level_path: &Path, objects_root: &Path, textures_root: &Path) -> XrfResult {
    self.write_to_path_with(level_path, objects_root, textures_root, HostLinkPolicy::Follow)
  }

  /// Writes the decompile: the sidecars of the scene and its objects, the objects, the library copies (skipping files
  /// that already hold them), the textures but a library object's own the root holds, then the scene at `level_path`
  /// with its parts beside it.
  ///
  /// Each file goes through a [`HostDestination`] at its root (the scene's directory, the objects root, the textures
  /// root) under `link_policy`. All are staged before the first is put in place, and each sidecar goes before what it
  /// describes, so a write that fails part way leaves a stray sidecar, never a decompile taken for authored work.
  ///
  /// # Errors
  ///
  /// Returns an error, writing nothing, when [`EditableLevelScene::check_writable`] refuses the scene, a name from data
  /// leaves its root, or a refused link already stands where a file goes; with no file changed, when one does not
  /// encode or cannot be staged; or when a staged file cannot be put in place.
  pub fn write_to_path_with(
    &self,
    level_path: &Path,
    objects_root: &Path,
    textures_root: &Path,
    link_policy: HostLinkPolicy,
  ) -> XrfResult {
    let write: LevelSceneWrite<'_> = self.check_write(level_path, objects_root, textures_root, link_policy)?;

    // Refused before anything is staged.
    self.scene.check_writable(level_path)?;
    self.stage_checked(write)?.publish()?;

    Ok(())
  }

  /// Resolves every path a write writes and checks each against its root's link policy, creating nothing, so a caller
  /// can refuse before it changes anything on disk. Whether the scene's part directory holds parts it would not write
  /// is left to [`EditableLevelScene::check_writable`].
  ///
  /// # Errors
  ///
  /// Returns an error when a name from data leaves its root, or a refused link already stands where a file goes.
  pub(crate) fn check_write(
    &self,
    level_path: &Path,
    objects_root: &Path,
    textures_root: &Path,
    link_policy: HostLinkPolicy,
  ) -> XrfResult<LevelSceneWrite<'_>> {
    let scene_root: HostDestination =
      HostDestination::new(level_path.parent().unwrap_or_else(|| Path::new("")), link_policy);
    let objects_root: HostDestination = HostDestination::new(objects_root, link_policy);
    let textures_root: HostDestination = HostDestination::new(textures_root, link_policy);
    let scene: Vec<PathBuf> = self.get_written_scene_paths(level_path)?;
    let objects: Vec<PathBuf> = self
      .objects
      .iter()
      .map(|object| object.get_path(objects_root.get_root()))
      .collect::<XrfResult<_>>()?;
    let library: Vec<LevelSceneLibraryPaths> = self
      .library
      .iter()
      .map(|file| file.get_paths(objects_root.get_root()))
      .collect::<XrfResult<_>>()?;
    let textures: Vec<LevelSceneTextureWrite<'_>> = self.get_written_textures(textures_root.get_root())?;

    for path in &scene {
      Self::check_file(&scene_root, path)?;
    }

    for path in &objects {
      Self::check_file(&objects_root, &ObjectProvenance::sidecar_path(path))?;
      Self::check_file(&objects_root, path)?;
    }

    for paths in &library {
      Self::check_file(&objects_root, &paths.object)?;
      Self::check_file(&objects_root, &paths.thumbnail)?;
    }

    for texture in &textures {
      Self::check_file(&textures_root, &texture.path)?;
    }

    Ok(LevelSceneWrite {
      level_path: level_path.to_path_buf(),
      scene_root,
      objects_root,
      textures_root,
      scene,
      objects,
      library,
      textures,
    })
  }

  /// Stages `write`, which [`Self::check_write`] made of this decompile, for the caller to publish once
  /// [`EditableLevelScene::check_writable`] accepts the scene: a forced decompile removes an earlier scene's stale parts
  /// between the two.
  ///
  /// # Errors
  ///
  /// Returns an error, with no file changed, when one does not encode or cannot be staged.
  pub(crate) fn stage_checked(&self, write: LevelSceneWrite<'_>) -> XrfResult<StagedBatch> {
    let LevelSceneWrite {
      level_path,
      scene_root,
      objects_root,
      textures_root,
      scene,
      objects,
      library,
      textures,
    } = write;
    let level_path: &Path = &level_path;
    let batch: StagedBatch = StagedBatch::default();

    Self::stage_file(
      &batch,
      &scene_root,
      &LevelSceneProvenance::sidecar_path(level_path),
      self.provenance.to_json()?.as_bytes(),
    )?;

    for (object, path) in self.objects.iter().zip(&objects) {
      Self::stage_file(
        &batch,
        &objects_root,
        &ObjectProvenance::sidecar_path(path),
        object.provenance.to_json()?.as_bytes(),
      )?;
    }

    // Every sidecar is staged by now, so the objects may follow in any order.
    self
      .objects
      .par_iter()
      .zip(&objects)
      .try_for_each(|(object, path)| Self::stage_file(&batch, &objects_root, path, &object.object.write_to_bytes()?))?;

    for (
      file,
      LevelSceneLibraryPaths {
        object: path,
        thumbnail,
      },
    ) in self.library.iter().zip(library)
    {
      if !Self::is_same_file(&path, &file.object) {
        Self::stage_file(&batch, &objects_root, &path, &file.object)?;
      }

      if let Some(bytes) = file
        .thumbnail
        .as_deref()
        .filter(|bytes| !Self::is_same_file(&thumbnail, bytes))
      {
        Self::stage_file(&batch, &objects_root, &thumbnail, bytes)?;
      }
    }

    for LevelSceneTextureWrite { texture, path } in textures {
      Self::stage_file(&batch, &textures_root, &path, &texture.bytes)?;
    }

    // The scene stages its own files, into the directories made and through the slots checked here.
    scene_root.create_root()?;

    for path in &scene {
      scene_root.prepare_file(&Self::get_relative(&scene_root, path)?)?;
    }

    self.scene.stage(level_path, &batch)?;

    Ok(batch)
  }

  /// `path`, which a getter joined below `destination`'s root, as the path below it.
  fn get_relative(destination: &HostDestination, path: &Path) -> XrfResult<HostRelativePath> {
    let relative: Option<&str> = path.strip_prefix(destination.get_root()).ok().and_then(Path::to_str);

    match relative {
      Some(relative) => HostRelativePath::new_file(relative, "Decompiled file"),
      None => Err(XrfError::invalid(format!(
        "{} does not lie below {}",
        format_path(path),
        format_path(destination.get_root())
      ))),
    }
  }

  /// Checks `path` against `destination`'s link policy as far as it exists, creating nothing.
  fn check_file(destination: &HostDestination, path: &Path) -> XrfResult {
    destination.resolve_file(&Self::get_relative(destination, path)?)?;

    Ok(())
  }

  /// Stages `bytes` for `path` below `destination` into `batch`, creating the root where this is its first file: a root
  /// is made only where something is written into it.
  fn stage_file(batch: &StagedBatch, destination: &HostDestination, path: &Path, bytes: &[u8]) -> XrfResult {
    let relative: HostRelativePath = Self::get_relative(destination, path)?;

    destination.create_root()?;

    let path: PathBuf = destination.prepare_file(&relative)?;

    batch.stage(&path, bytes)?;

    Ok(())
  }
}
