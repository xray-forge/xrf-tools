use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Mutex;

use xrf_error::XrfResult;
use xrf_fs::{DirectorySource, FileSource, HostRelativePath, format_portable_path};
use xrf_job::JobHandle;
use xrf_level::{BuildAimapFile, BuildCformFile, BuildPrjFile, LevelAiFile, LevelDetailsFile, LevelLightsFile};
use xrf_shaders::ShaderCompilerFile;

use crate::ai::ai_map_covers::AiMapCovers;
use crate::compile::level_compilation::LevelCompilation;
use crate::compile::level_compile_report::LevelCompileReport;
use crate::compile::level_compile_request::LevelCompileRequest;
use crate::compile::level_compile_sources::LevelCompileSources;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::compile::level_compiler::LevelCompiler;
use crate::detail::detail_step::DetailStep;
use crate::tests::ai::ai_map::aimap;
use crate::tests::detail::detail_step::Fixture;

// Textures that keep the name of every file a compile read through them.
struct RecordedTextures {
  textures: DirectorySource,
  reads: Mutex<BTreeSet<String>>,
}

impl FileSource for RecordedTextures {
  fn read(&self, path: &HostRelativePath) -> XrfResult<Option<Vec<u8>>> {
    self.reads.lock().unwrap().insert(format_portable_path(path));

    self.textures.read(path)
  }

  fn describe(&self) -> String {
    self.textures.describe()
  }
}

fn read(directory: &Path, names: &[&str]) -> XrfResult<BTreeMap<String, Vec<u8>>> {
  names
    .iter()
    .map(|name| Ok((String::from(*name), std::fs::read(directory.join(name))?)))
    .collect()
}

#[test]
fn compiles_files_in_memory_as_a_directory_and_reads_textures_only_through_their_source() -> XrfResult {
  let fixture: Fixture = Fixture::new(file!(), "in_memory")?;

  Fixture::write(&fixture.level.join(BuildAimapFile::FILE_NAME), |writer| {
    aimap().write(writer)
  })?;

  let inputs: BTreeMap<String, Vec<u8>> = read(
    &fixture.level,
    &[
      BuildAimapFile::FILE_NAME,
      BuildCformFile::FILE_NAME,
      BuildPrjFile::FILE_NAME,
      DetailStep::SOURCE,
      LevelLightsFile::FILE_NAME,
    ],
  )?;
  let request: LevelCompileRequest = LevelCompileRequest {
    ai_covers: AiMapCovers::Full,
    ..fixture.request_steps(&[LevelCompileStep::Details, LevelCompileStep::Ai], false)
  };
  let written: LevelCompileReport = LevelCompiler::compile(&request, &JobHandle::inert())?;
  let textures: RecordedTextures = RecordedTextures {
    textures: DirectorySource::new(request.get_textures_roots()),
    reads: Mutex::new(BTreeSet::new()),
  };
  let compiled: LevelCompilation = LevelCompiler::compile_sources(
    LevelCompileSources {
      level: String::from("test_level"),
      files: inputs,
      compiler_shaders: Some(std::fs::read(fixture.gamedata.join(ShaderCompilerFile::FILE_NAME))?),
      textures: &textures,
    },
    &request.get_settings(),
    &JobHandle::inert(),
  )?;
  let runs = |report: &LevelCompileReport| report.steps.iter().map(|step| step.step).collect::<Vec<_>>();

  assert_eq!(
    compiled.files,
    read(&fixture.level, &[LevelAiFile::FILE_NAME, LevelDetailsFile::FILE_NAME])?,
    "only the files the steps write, as a directory's compile writes them"
  );
  assert_eq!(runs(&compiled.report), runs(&written));
  assert_eq!(compiled.report.level, "test_level");
  assert_eq!(
    textures.reads.into_inner().unwrap(),
    BTreeSet::from([String::from("ground.thm")]),
    "the opaque texture's image is never read"
  );

  Ok(())
}

#[test]
fn refuses_files_in_memory_lacking_a_steps_input_or_library_before_running_anything() -> XrfResult {
  let fixture: Fixture = Fixture::new(file!(), "in_memory_missing")?;
  let request: LevelCompileRequest = fixture.request_steps(&[LevelCompileStep::Details], false);
  let refuse = |files: &[&str], compiler_shaders: Option<Vec<u8>>| -> XrfResult<String> {
    Ok(
      LevelCompiler::compile_sources(
        LevelCompileSources {
          level: String::from("test_level"),
          files: read(&fixture.level, files)?,
          compiler_shaders,
          textures: &DirectorySource::default(),
        },
        &request.get_settings(),
        &JobHandle::inert(),
      )
      .unwrap_err()
      .to_string(),
    )
  };
  let missing: String = refuse(&[BuildPrjFile::FILE_NAME, DetailStep::SOURCE], Some(Vec::new()))?;
  let library: String = refuse(
    &[
      BuildCformFile::FILE_NAME,
      BuildPrjFile::FILE_NAME,
      DetailStep::SOURCE,
      LevelLightsFile::FILE_NAME,
    ],
    None,
  )?;

  assert!(
    missing.contains("details step needs build.cform, which the level test_level does not hold"),
    "{missing}"
  );
  assert!(
    library.contains("details step needs shaders_xrlc.xr, which is not given"),
    "{library}"
  );

  Ok(())
}
