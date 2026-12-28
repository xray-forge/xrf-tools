use std::path::PathBuf;

use xray_level::{BuildAimapFile, BuildCformFile, LevelAiFile};
use xrf_error::XrfResult;
use xrf_geometry::BvhTracer;
use xrf_job::JobHandle;
use xrf_report::Status;

use crate::ai::ai_map::AiMap;
use crate::ai::ai_map_compilation::AiMapCompilation;
use crate::ai::ai_map_compiler::AiMapCompiler;
use crate::ai::ai_map_covers::AiMapCovers;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::ai::ai_map_request::AiMapRequest;
use crate::compile::level_compile_report::LevelCompileReport;
use crate::compile::level_compile_request::LevelCompileRequest;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::compile::level_compile_step_report::LevelCompileStepReport;
use crate::compile::level_compile_step_run::LevelCompileStepRun;
use crate::compile::level_compiler::LevelCompiler;
use crate::ray::ray_scene::RayScene;
use crate::ray::ray_trace_device::RayTraceDevice;
use crate::ray::ray_tracing::RayTracing;
use crate::shadow::shadow_materials::ShadowMaterials;
use crate::tests::ai::ai_map::aimap;
use crate::tests::detail::detail_step::Fixture;

fn level(name: &str, aimap: &BuildAimapFile) -> XrfResult<Fixture> {
  let fixture: Fixture = Fixture::new(file!(), name)?;

  Fixture::write(&fixture.level.join(BuildAimapFile::FILE_NAME), |writer| {
    aimap.write(writer)
  })?;

  Ok(fixture)
}

fn request(fixture: &Fixture, covers: AiMapCovers, is_forced: bool) -> LevelCompileRequest {
  LevelCompileRequest {
    ai_covers: covers,
    ..fixture.request_steps(&[LevelCompileStep::Ai], is_forced)
  }
}

fn run(report: &LevelCompileReport) -> &LevelCompileStepRun {
  &report.steps[0].run
}

#[test]
fn reports_the_spans_of_its_work_in_the_order_they_started() -> XrfResult {
  let fixture: Fixture = level("spans", &aimap())?;
  let report: LevelCompileReport =
    LevelCompiler::compile(&request(&fixture, AiMapCovers::Full, false), &JobHandle::inert())?;
  let step: &LevelCompileStepReport = &report.steps[0];
  let names: Vec<&str> = step.phases.iter().map(|span| span.name.as_str()).collect();

  assert_eq!(
    names,
    [
      "input",
      "ray model",
      "nodes",
      "backend start",
      "corner covers",
      "other covers",
      "save",
      "graph check",
      "files"
    ]
  );
  assert!(step.phases.windows(2).all(|pair| pair[0].start <= pair[1].start));
  assert!(step.phases.iter().all(|span| span.duration <= step.duration));

  Ok(())
}

#[test]
fn writes_the_map_the_compiler_compiles_and_checks_it_as_a_graph() -> XrfResult {
  let fixture: Fixture = level("full", &aimap())?;
  let report: LevelCompileReport =
    LevelCompiler::compile(&request(&fixture, AiMapCovers::Full, false), &JobHandle::inert())?;
  let cform: BuildCformFile = BuildCformFile::read_from_path(&fixture.level.join(BuildCformFile::FILE_NAME))?;
  let tracer: BvhTracer = cform.build_tracer();
  let shadows: ShadowMaterials = ShadowMaterials::new_opaque(cform.raycast_faces.len());
  let expected: AiMapCompilation = AiMapCompiler::compile(
    AiMapRequest {
      aimap: &aimap(),
      covers: AiMapCovers::Full,
      scene: Some(RayScene {
        tracer: &tracer,
        shadows: &shadows,
      }),
      tracing: &RayTracing::on_cpu(),
      identity: None,
    },
    &JobHandle::inert(),
  )?;
  let written: AiMap = AiMap::read_from_path(&fixture.level.join(LevelAiFile::FILE_NAME))?;

  assert_eq!(written.nodes, expected.map.nodes);

  let LevelCompileStepRun::AiMapCompiler {
    covers,
    traced_on,
    guid,
    stats,
    graph,
  } = run(&report)
  else {
    panic!("the AI map compiler ran: {report:?}");
  };

  assert_eq!((*covers, *guid), (AiMapCovers::Full, AiMapGuid::Derived));
  assert_eq!(traced_on, &Some(RayTraceDevice::Cpu { fallback: None }));
  assert_eq!((stats.nodes, stats.components), (4, 1));
  assert_eq!(graph.status(), Status::Passed);

  Ok(())
}

#[test]
fn refuses_to_overwrite_the_map_unless_forced_and_keeps_its_identity() -> XrfResult {
  let fixture: Fixture = level("forced", &aimap())?;
  let output: PathBuf = fixture.level.join(LevelAiFile::FILE_NAME);

  LevelCompiler::compile(&request(&fixture, AiMapCovers::None, false), &JobHandle::inert())?;

  let first: AiMap = AiMap::read_from_path(&output)?;
  let error: String = LevelCompiler::compile(&request(&fixture, AiMapCovers::None, false), &JobHandle::inert())
    .unwrap_err()
    .to_string();

  assert!(error.contains("force it to replace them"), "{error}");

  let report: LevelCompileReport =
    LevelCompiler::compile(&request(&fixture, AiMapCovers::Full, true), &JobHandle::inert())?;

  assert!(matches!(
    run(&report),
    LevelCompileStepRun::AiMapCompiler {
      guid: AiMapGuid::Kept,
      ..
    }
  ));
  assert_eq!(AiMap::read_from_path(&output)?.file.header.guid, first.file.header.guid);

  Ok(())
}

#[test]
fn compiles_with_no_covers_from_the_nodes_alone() -> XrfResult {
  let fixture: Fixture = level("draft", &aimap())?;

  for input in [BuildCformFile::FILE_NAME, "build.prj"] {
    xrf_fs::remove_file(fixture.level.join(input))?;
  }

  let report: LevelCompileReport = LevelCompiler::compile(
    &LevelCompileRequest {
      gamedata: fixture.level.join("no game data"),
      ..request(&fixture, AiMapCovers::None, false)
    },
    &JobHandle::inert(),
  )?;

  assert!(matches!(
    run(&report),
    LevelCompileStepRun::AiMapCompiler {
      covers: AiMapCovers::None,
      traced_on: None,
      ..
    }
  ));

  Ok(())
}

#[test]
fn refuses_a_map_linking_a_node_to_itself_leaving_none_written() -> XrfResult {
  let mut looped: BuildAimapFile = aimap();

  looped.nodes[0].links[0] = 0;

  let fixture: Fixture = level("self_link", &looped)?;
  let error: String = LevelCompiler::compile(&request(&fixture, AiMapCovers::None, false), &JobHandle::inert())
    .unwrap_err()
    .to_string();

  assert!(error.contains("graph check"), "{error}");
  assert!(!fixture.level.join(LevelAiFile::FILE_NAME).exists());

  Ok(())
}
