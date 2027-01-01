use xray_spawn_builder::{GameSpawnBuild, GameSpawnSources, SpawnLevelSource};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearch, XraySearchPlan, XrayVfs};

use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::record::{BuildFile, BuildUnit, FileDigest, RecordPath};
use crate::rule::AssetFinding;
use crate::spawn::{GameSpawnConfigs, GameSpawnLevelFiles, GameSpawnRecipe};
use crate::tree::{AssetTree, AssetTreeWriter};

/// Builds the game spawns of a tree from the levels compiled for it.
pub(crate) struct GameSpawnCompile<'a> {
  pub(crate) source: &'a AssetTree,
  pub(crate) writer: &'a AssetTreeWriter<'a>,
  /// Files given by the units before the spawns, so a level left by an earlier compile is not used as one of this
  /// compile.
  pub(crate) written: HashMap<RecordPath, FileDigest>,
}

impl GameSpawnCompile<'_> {
  /// Builds the spawn `planned`. A spawn that its levels do not build is refused.
  ///
  /// # Errors
  ///
  /// Returns an error when the recipe cannot be read or the spawn cannot be staged.
  pub(crate) fn compile(&self, planned: &CompileUnit) -> XrfResult<CompiledUnit> {
    let asset: &XrayLogicalPath = &planned.unit.asset;
    let path: XrayLogicalPath = GameSpawnRecipe::get_path(asset)?;
    let recipe: Vec<u8> = self.source.read_listed(&path)?;
    let mut record: BuildUnit = BuildUnit {
      version: planned.unit.rule.get_version(),
      reads: vec![BuildFile {
        path: RecordPath::from(&path),
        digest: FileDigest::of(&recipe),
      }],
      uses: Vec::new(),
      writes: Vec::new(),
      gives: Vec::new(),
    };
    let bytes: Vec<u8> = match self.build(recipe, &mut record) {
      Ok(bytes) => bytes,
      Err(error) => return Ok(CompiledUnit::Refused(AssetFinding::new(asset, error.to_string()))),
    };

    record.writes.push(BuildFile {
      path: RecordPath::from(asset),
      digest: FileDigest::of(&bytes),
    });

    Ok(CompiledUnit::Built {
      writes: vec![self.writer.write(asset, &bytes)?],
      record,
    })
  }

  /// Builds the spawn of `recipe` and adds its inputs to `record`.
  ///
  /// # Errors
  ///
  /// Returns an error when the recipe, a config or a level does not read, a level was not compiled, or the levels build
  /// no spawn.
  fn build(&self, recipe: Vec<u8>, record: &mut BuildUnit) -> XrfResult<Vec<u8>> {
    let recipe: GameSpawnRecipe = GameSpawnRecipe::read_from_bytes(recipe)?;
    let search: XraySearch = XraySearchPlan::new()
      .with_root_mode("rawdata", self.source.get_root(), XrayMountMode::Directory)?
      .open_in(XrayVfs::new().with_read_trace())?;
    let configs: GameSpawnConfigs = GameSpawnConfigs::read(&search)?;
    let levels: Vec<SpawnLevelSource> = recipe
      .levels
      .iter()
      .map(|name| self.read_level(name, record))
      .collect::<XrfResult<_>>()?;

    for path in self.source.list_files() {
      if search
        .get_vfs()
        .get_read_trace()
        .is_some_and(|trace| trace.get(path.as_str()).is_some())
      {
        record.reads.push(BuildFile {
          path: RecordPath::from(path),
          digest: self.get_digest(path)?,
        });
      }
    }

    let build: GameSpawnBuild = GameSpawnSources {
      level_list: configs.get_level_list().clone(),
      classes: configs.classes,
      levels,
    }
    .build(&recipe.get_options())?;
    let mut bytes: Vec<u8> = Vec::new();

    build.spawn.write_to(&mut bytes)?;

    Ok(bytes)
  }

  /// Reads the level `name` as this compile gives it.
  fn read_level(&self, name: &str, record: &mut BuildUnit) -> XrfResult<SpawnLevelSource> {
    let files: GameSpawnLevelFiles = GameSpawnLevelFiles::of(name)?;
    let mut read = |path: &XrayLogicalPath| -> XrfResult<Option<Vec<u8>>> {
      let path_on_record: RecordPath = RecordPath::from(path);
      let Some(digest) = self.written.get(&path_on_record) else {
        return Ok(None);
      };

      record.uses.push(BuildFile {
        path: path_on_record,
        digest: *digest,
      });
      self.writer.read(path)
    };
    let missing =
      |path: &XrayLogicalPath| XrfError::not_found(format!("this compile gives no {path}, which it is built from"));

    Ok(SpawnLevelSource {
      name: name.to_owned(),
      ai_map: read(&files.ai_map)?.ok_or_else(|| missing(&files.ai_map))?,
      spawn: read(&files.spawn)?.ok_or_else(|| missing(&files.spawn))?,
      game: read(&files.game)?,
    })
  }

  fn get_digest(&self, path: &XrayLogicalPath) -> XrfResult<FileDigest> {
    // Configs are kept files, so this compile gave them unchanged.
    match self.written.get(&RecordPath::from(path)) {
      Some(digest) => Ok(*digest),
      None => Ok(FileDigest::of(&self.source.read_listed(path)?)),
    }
  }
}
