use std::sync::Arc;

use xrf_engine_target::XrayEngineResolution;
use xrf_error::XrfResult;
use xrf_job::parallel;
use xrf_ltx::LtxDialect;
use xrf_session::{SessionDerived, SessionParts, SessionSnapshot};
use xrf_vfs::{XrayInputRecord, XrayRoots, XraySearch, XrayVfsHost};
use xrf_visual::SectorOutline;

use crate::level::drawn_reads::DrawnReads;
use crate::level::recorded_read::RecordedRead;
use crate::level::spawned_reads::SpawnedReads;
use crate::level::{LevelBundle, LevelConfigs, LevelSource, SelectedLevel};
use crate::parts::{
  LevelCollisionFormPart, LevelGeometryPart, LevelMapDescription, LevelMapPart, LevelSectionsPart, LevelSpawnPart,
  LevelStart, LevelStartPart, LevelSurfacesPart, LevelTexturesPart,
};
use crate::report::LevelReport;

/// Reads a compiled level through the shared asset state, on open and again after a commit changes its files.
pub struct OpenedLevel;

/// An open's reads: the level's bundle, its sectors' outlines, and every other read as a part.
struct BundledReads {
  bundle: LevelBundle,
  outlines: Vec<SectorOutline>,
  parts: SessionParts,
}

impl OpenedLevel {
  /// Reads the level `source` names through `search`, recording its bundle as inputs. Geometry, surfaces, textures,
  /// map, spawn, sections and start are kept as parts with their own inputs; `engine` decides how configs are read.
  pub fn read(
    search: XraySearch,
    source: LevelSource,
    roots: XrayRoots,
    dialect: Arc<dyn LtxDialect>,
    engine: impl FnOnce(&XraySearch, &XrayRoots) -> XrayEngineResolution,
  ) -> XrfResult<SessionDerived<SelectedLevel>> {
    xrf_profiler::scope!("level open");

    let inputs: XrayInputRecord = XrayInputRecord::new();
    let search: XraySearch = search.with_recording(&inputs);
    let configs: LevelConfigs = LevelConfigs {
      roots: roots.clone(),
      dialect: Arc::clone(&dialect),
    };
    let BundledReads {
      bundle,
      outlines,
      parts,
    } = Self::open(&source, &search, &configs)?;
    let engine: XrayEngineResolution = engine(&search, &roots);

    Ok(SessionDerived {
      value: SelectedLevel {
        derived_data: None,
        dialect,
        engine,
        level: bundle.level,
        outlines,
        roots,
        source,
        visuals: bundle.visuals,
      },
      inputs,
      parts,
    })
  }

  /// Re-reads the open level with its original source, roots, dialect, engine and cache through `host`, mounting roots
  /// as needed.
  pub fn derive(
    current: &SessionSnapshot<SelectedLevel>,
    host: &XrayVfsHost,
  ) -> XrfResult<SessionDerived<SelectedLevel>> {
    let derived: SessionDerived<SelectedLevel> = Self::read(
      host.search(&current.roots)?,
      current.source.clone(),
      current.roots.clone(),
      Arc::clone(&current.dialect),
      |_, _| current.engine.clone(),
    )?;

    Ok(SessionDerived {
      value: SelectedLevel {
        derived_data: current.derived_data.clone(),
        ..derived.value
      },
      ..derived
    })
  }

  /// Reads the level drawn and what stands in it in parallel, outlines its sectors, decides its start, and keeps each
  /// read as a part. `search` records only the bundle; parts record their own reads.
  fn open(source: &LevelSource, search: &XraySearch, configs: &LevelConfigs) -> XrfResult<BundledReads> {
    let (drawn, spawned) = parallel::join(
      || DrawnReads::read(source, search),
      || SpawnedReads::read(source, search, configs),
    );
    let DrawnReads {
      bundle,
      geometry,
      surfaces,
      textures,
    } = drawn?;
    let SpawnedReads {
      spawn,
      form,
      open,
      sections,
    } = spawned;
    let outlines: Vec<SectorOutline> = bundle
      .level
      .get_sectors()
      .iter()
      .enumerate()
      .map(|(index, sector)| SectorOutline::of(&bundle.visuals, index as u32, sector.root))
      .collect();
    let start: Option<LevelStart> = LevelStartPart::resolve(
      spawn.value.as_deref().ok(),
      SectorOutline::merge_bounds(&outlines).as_ref(),
      &open.value,
    );

    LevelReport::start(source, start.as_ref());

    let map: RecordedRead<Option<LevelMapDescription>> = {
      xrf_profiler::scope!("level map");

      RecordedRead::of(search, |search| LevelMapPart::read(source, search))
    };
    let mut parts: SessionParts = LevelSpawnPart::with(SessionParts::new(), spawn.value, spawn.inputs);

    parts = LevelCollisionFormPart::with(parts, form.value, form.inputs);
    parts = LevelStartPart::with(parts, start, open.inputs);
    parts = LevelGeometryPart::with(parts, geometry.value, geometry.inputs);
    parts = LevelSurfacesPart::with(parts, Arc::new(surfaces.value), surfaces.inputs);
    parts = LevelTexturesPart::with(parts, Arc::new(textures.value), textures.inputs);
    parts = LevelMapPart::with(parts, map.value, map.inputs);

    if let Some(sections) = sections {
      parts = LevelSectionsPart::with(parts, sections.value, sections.inputs);
    }

    Ok(BundledReads {
      bundle,
      outlines,
      parts,
    })
  }
}
