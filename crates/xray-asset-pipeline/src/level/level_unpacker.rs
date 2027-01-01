use xray_gamemtl::GameMtlFile;
use xray_level_compiler::{CompilerTexture, LevelCompileStep, LevelCompiler};
use xray_level_rawdata::parts::{LevelBreakableConversion, LevelSceneExporter};
use xray_level_rawdata::{
  LevelBuildExport, LevelBuildExporter, LevelBuildImpostorLimit, LevelBuildSources, LevelDecompileOptions,
  LevelDecompileSources, LevelSceneDecompile, LevelSceneDecompiler, LevelSceneFinding,
};
use xray_shaders::ShaderLibraryFile;
use xray_thm::{ThmFile, ThmTextureFlag};
use xrf_collections::{BTreeMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_job::JobHandle;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::decompile::{DecompilePlan, DecompiledFile, DecompiledUnit, PlannedLevel};
use crate::level::level_libraries::LevelLibraries;
use crate::level::level_packer::LevelPacker;
use crate::level::level_paths::LevelPaths;
use crate::level::unpacked_level::UnpackedLevel;
use crate::rule::{AssetFinding, AssetRule, AssetUnit};
use crate::tree::AssetListing;

/// Unpacks a level's directory into the scene it is built from, then builds the scene to check it.
///
/// The level is kept as its files when the scene does not build, or when the scene would also give a file that must be
/// kept, since rawdata stores a level in one form only. A file that the scene does not give is kept beside it.
pub(crate) struct LevelUnpacker<'a> {
  pub(crate) gamedata: &'a XraySearch,
  pub(crate) listing: &'a AssetListing,
  pub(crate) plan: &'a DecompilePlan<'a>,
  pub(crate) libraries: &'a LevelLibraries,
  pub(crate) job: &'a JobHandle,
}

impl LevelUnpacker<'_> {
  /// Unpacks `level` into rawdata units.
  ///
  /// # Errors
  ///
  /// Returns an error when a file of the level cannot be read, or the job is cancelled.
  pub(crate) fn unpack(&self, level: &PlannedLevel<'_>) -> XrfResult<UnpackedLevel> {
    let refused: Vec<AssetFinding> = level
      .files
      .iter()
      .filter_map(|file| self.refuse(file.get_logical_path()))
      .collect();

    if let Some(first) = refused.first() {
      let reason: String = format!("its file {} is refused", first.path);

      return self.keep(level, refused, reason);
    }

    match self.unpack_scene(level) {
      Err(error) => {
        // A cancelled decompile says nothing about the level.
        self.job.check_cancelled()?;
        self.keep(level, refused, error.to_string())
      }
      unpacked => unpacked,
    }
  }

  /// Returns the reason no rule takes the file at `path`, or `None` when one does.
  fn refuse(&self, path: &XrayLogicalPath) -> Option<AssetFinding> {
    self
      .listing
      .find_ambiguity(path)
      .cloned()
      .or_else(|| AssetUnit::of_gamedata(path).err())
      .map(AssetFinding::from)
  }

  /// Keeps the level as its files, each by its own rule, except those in `refused`. `reason` says why.
  fn keep(&self, level: &PlannedLevel<'_>, mut refused: Vec<AssetFinding>, reason: String) -> XrfResult<UnpackedLevel> {
    let level_file: XrayLogicalPath = LevelPaths::get_level_file(&level.asset)?;
    let mut units: Vec<DecompiledUnit> = Vec::with_capacity(level.files.len());

    for file in &level.files {
      let path: &XrayLogicalPath = file.get_logical_path();

      if refused.iter().any(|finding| finding.path == *path) {
        continue;
      }

      let bytes: Vec<u8> = self.gamedata.read_asset(file)?;

      if *path == level_file {
        units.push(DecompiledUnit::keep(path, bytes, Some(reason.clone())));
        continue;
      }

      if self.plan.keeps(path) {
        units.push(DecompiledUnit::keep(path, bytes, None));
        continue;
      }

      match DecompiledUnit::of(AssetUnit::new(path, AssetRule::of_asset(path)), bytes) {
        Ok(unit) => units.push(unit),
        Err(error) => refused.push(error.into()),
      }
    }

    Ok(UnpackedLevel {
      units,
      refused,
      incomplete: Vec::new(),
    })
  }

  /// Unpacks the level into its scene and the files the scene does not give.
  ///
  /// # Errors
  ///
  /// Returns an error when the level does not decompile, its scene does not build, or the rawdata would lack a file the
  /// build needs.
  fn unpack_scene(&self, level: &PlannedLevel<'_>) -> XrfResult<UnpackedLevel> {
    let asset: &XrayLogicalPath = &level.asset;
    let decompiled: LevelSceneDecompile = self.decompile(level)?;
    let build: LevelBuildExport = self.build(&decompiled)?;
    let implicit: Vec<String> = self.find_implicit_textures(asset, &build)?;
    let own_textures: Vec<DecompiledFile> = self.get_own_textures(asset, &build, &implicit)?;
    let steps: Vec<LevelCompileStep> = LevelPacker::get_steps(build.details.is_some(), build.ai_map.is_some());
    let built: HashSet<&str> = build
      .get_file_names()
      .into_iter()
      .chain(build.get_part_paths())
      .chain(LevelSceneExporter::export(&decompiled.scene, &build.entities)?.into_keys())
      .collect();
    // Files that the scene's objects came from, including parts that no breakable places, which the game never loads.
    let objects: HashSet<&str> = decompiled
      .provenance
      .geometry
      .iter()
      .flat_map(|geometry| &geometry.objects)
      .map(|object| object.source.as_str())
      .collect();
    let mut kept: Vec<String> = Vec::new();
    let mut units: Vec<DecompiledUnit> = Vec::new();

    for file in &level.files {
      let path: &XrayLogicalPath = file.get_logical_path();
      let name: String = LevelPaths::get_name(asset, path)?;
      let is_built: bool = built.contains(name.as_str());
      let is_part: bool = LevelBreakableConversion::is_part_path(&name);
      let is_given: bool =
        !LevelPacker::is_intermediate(&name) && (is_built || LevelCompiler::is_output(&name, &steps, &implicit));

      if self.plan.keeps(path) && (is_given || is_part) {
        return Err(XrfError::unsupported(format!(
          "its file {name} is to be held as it is, which its scene would give too"
        )));
      }

      if is_part && !is_built {
        // The glass of a part that no breakable places is saved as an object, and built only once placed.
        if objects.contains(name.as_str()) {
          continue;
        }

        // Parts are numbered in scene order, so a missing one would give its number to the next.
        return Err(XrfError::unsupported(format!(
          "its scene would not give its breakable part {name} back"
        )));
      }

      if !is_given {
        units.push(DecompiledUnit::keep(
          path,
          self.gamedata.read_asset(file)?,
          LevelSceneDecompiler::is_source_file(&name).then(|| {
            match decompiled
              .provenance
              .findings
              .iter()
              .find(|finding| finding.file == name)
            {
              Some(finding) => format!("the level's scene would not give it back: {}", finding.reason),
              None => String::from("the level's scene would not give it back"),
            }
          }),
        ));
        kept.push(name);
      }
    }

    let incomplete: Vec<AssetFinding> = decompiled
      .provenance
      .findings
      .iter()
      .chain(&build.findings)
      // The contents of a kept file are not lost.
      .filter(|finding| !kept.contains(&finding.file))
      .map(|finding| Self::refuse_finding(asset, finding))
      .collect();

    units.push(Self::get_scene(asset, decompiled, own_textures)?);

    Ok(UnpackedLevel {
      units,
      refused: Vec::new(),
      incomplete,
    })
  }

  fn decompile(&self, level: &PlannedLevel<'_>) -> XrfResult<LevelSceneDecompile> {
    let name: &str = level.asset.file_name();
    let (game_materials, compiler_shaders) = self.libraries.get_required()?;
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    for file in &level.files {
      let path: String = LevelPaths::get_name(&level.asset, file.get_logical_path())?;

      if LevelSceneDecompiler::is_source_file(&path) {
        files.insert(path, self.gamedata.read_asset(file)?);
      }
    }

    let decompiled: LevelSceneDecompile = LevelSceneDecompiler::decompile_with(
      LevelDecompileSources {
        level: name.to_owned(),
        files,
        game_spawn: self.libraries.game_spawn.clone(),
        game_materials: Some(game_materials.clone()),
        compiler_shaders: Some(compiler_shaders.clone()),
      },
      &LevelDecompileOptions {
        // The level's own files give its details back exactly.
        is_restoring_details: false,
        ..LevelDecompileOptions::new(name)
      },
      self.job,
    )?;

    if decompiled.provenance.geometry.is_none() {
      return Err(XrfError::unsupported(
        "its directory holds no geometry to come back from",
      ));
    }

    Ok(decompiled)
  }

  /// Builds the scene as a compile of the rawdata would, with every texture's description where the compile looks for
  /// it.
  fn build(&self, decompiled: &LevelSceneDecompile) -> XrfResult<LevelBuildExport> {
    let (game_materials, _) = self.libraries.get_required()?;
    let shaders: Option<ShaderLibraryFile> = self
      .libraries
      .shaders
      .as_ref()
      .map(|library| ShaderLibraryFile::read_from_bytes(library.bytes.to_vec()))
      .transpose()?;
    let build: LevelBuildExport = LevelBuildExporter::export(
      &decompiled.scene,
      &LevelBuildSources {
        objects: None,
        game_materials: &GameMtlFile::read_from_bytes(game_materials.bytes.to_vec())?,
        textures: None,
        shaders: shaders.as_ref(),
        impostor_limit: LevelBuildImpostorLimit::default(),
        held: Some(decompiled),
      },
    )?;
    let mut missing: Vec<String> = Vec::new();

    for name in CompilerTexture::list_names(&build.project) {
      if self.find_description(&name)?.is_none() {
        missing.push(name);
      }
    }

    match missing.as_slice() {
      [] => Ok(build),
      [first, ..] => Err(XrfError::unsupported(format!(
        "the gamedata holds no .thm of {} of its textures, such as {first}, which its compile needs",
        missing.len()
      ))),
    }
  }

  /// Finds the textures of `build` that the level lights by their own maps, some of which may be in its directory.
  fn find_implicit_textures(&self, level: &XrayLogicalPath, build: &LevelBuildExport) -> XrfResult<Vec<String>> {
    let mut implicit: Vec<String> = Vec::new();

    for name in CompilerTexture::list_names(&build.project) {
      // Only a level that has the texture's map can have it as a file.
      if self.plan.find(&format!("{level}\\{name}.dds"))?.is_none() {
        continue;
      }

      let Some(description) = self.find_description(&name)? else {
        continue;
      };

      if ThmFile::read_from_bytes(self.gamedata.read_asset(description)?)?
        .texture_param
        .is_some_and(|parameters| parameters.flags.has(ThmTextureFlag::ImplicitLighted))
      {
        implicit.push(name);
      }
    }

    Ok(implicit)
  }

  /// Returns the own textures that the compile of `level` needs: images that xrLC loads and the gamedata has only as
  /// the level's light map of the texture, as for a shipped game's terrain. The map's colour is the image's, and its
  /// alpha is the light that the compile bakes again.
  ///
  /// # Errors
  ///
  /// Returns an error when the gamedata has no image for a texture of `build` that xrLC loads, a `.thm` does not read,
  /// or a map cannot be read.
  fn get_own_textures(
    &self,
    level: &XrayLogicalPath,
    build: &LevelBuildExport,
    implicit: &[String],
  ) -> XrfResult<Vec<DecompiledFile>> {
    let mut own: Vec<DecompiledFile> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    for name in CompilerTexture::list_names(&build.project) {
      if self.plan.find(&format!("textures\\{name}.dds"))?.is_some() {
        continue;
      }

      let Some(description) = self.find_description(&name)? else {
        continue;
      };
      let is_loaded: bool = ThmFile::read_from_bytes(self.gamedata.read_asset(description)?)?
        .texture_param
        .is_some_and(|parameters| CompilerTexture::is_image_loaded(&name, &parameters));

      if !is_loaded {
        continue;
      }

      let map: Option<&XrayAsset> = if implicit.contains(&name) {
        self.plan.find(&format!("{level}\\{name}.dds"))?
      } else {
        None
      };

      match map {
        Some(map) => own.push(DecompiledFile {
          path: LevelPaths::get_own_image(level, &name)?,
          bytes: self.gamedata.read_asset(map)?,
        }),
        None => missing.push(name),
      }
    }

    match missing.as_slice() {
      [] => Ok(own),
      [first, ..] => Err(XrfError::unsupported(format!(
        "the gamedata holds no image of {} of its textures, such as {first}, which its compile loads",
        missing.len()
      ))),
    }
  }

  /// Finds the `.thm` of the texture `name`.
  fn find_description(&self, name: &str) -> XrfResult<Option<&XrayAsset>> {
    self.plan.find(&format!("textures\\{name}.thm"))
  }

  /// Returns the unit of the scene, with the own textures that its compile needs.
  fn get_scene(
    asset: &XrayLogicalPath,
    decompiled: LevelSceneDecompile,
    own_textures: Vec<DecompiledFile>,
  ) -> XrfResult<DecompiledUnit> {
    let mut files: Vec<DecompiledFile> = own_textures;

    for file in decompiled.into_rawdata_files()? {
      let path: XrayLogicalPath = XrayLogicalPath::new(&file.path.to_string_lossy())?;

      if LevelPaths::find_of_source(&path).as_ref() != Some(asset) {
        return Err(XrfError::unsupported(format!(
          "its scene holds {path}, which rawdata would not tell for a file of it"
        )));
      }

      files.push(DecompiledFile {
        path,
        bytes: file.bytes,
      });
    }

    Ok(DecompiledUnit {
      unit: AssetUnit::new(asset, AssetRule::Level),
      files,
      unconverted: None,
    })
  }

  /// Reports `finding` of the scene of `level` as one of its file.
  pub(crate) fn refuse_finding(level: &XrayLogicalPath, finding: &LevelSceneFinding) -> AssetFinding {
    AssetFinding::new(
      &level.join(&finding.file).unwrap_or_else(|_| level.clone()),
      format!("{}: {}", finding.object, finding.reason),
    )
  }
}
