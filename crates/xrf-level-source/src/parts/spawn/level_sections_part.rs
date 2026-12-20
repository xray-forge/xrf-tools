use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxResolution};
use xrf_material::XrayReducedTextures;
use xrf_session::{SessionPart, SessionPartId, SessionParts, SessionSnapshot};
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::{LevelConfigs, LevelSource, SelectedLevel};
use crate::parts::{LevelSpawn, LevelSpawnPart, ResolvedConfigs};
use crate::report::LevelReport;

/// Change event name of the sections part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_SECTIONS_PART: &str = "sections";

/// Sections of the resolved `system.ltx` the level's spawned objects name, which their lights are read from.
pub struct LevelSectionsPart;

impl SessionPart for LevelSectionsPart {
  type Value = XrfResult<Arc<Ltx>>;

  const NAME: &'static str = LEVEL_SECTIONS_PART;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelSpawnPart>()];
}

impl LevelSectionsPart {
  /// Returns the sections the open level's objects name plus [`XrayReducedTextures::SECTION`], read at open or on first
  /// request.
  ///
  /// # Errors
  ///
  /// Returns the spawn or config read error, repeated on later requests.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<Ltx>> {
    current.parts.get_or_record::<Self>(search, |search| {
      let spawn: Arc<LevelSpawn> = LevelSpawnPart::get(current, search)?;

      Self::read(&current.source, search, &LevelConfigs::of(current), &spawn)
    })
  }

  /// Returns the open level's sections if already read.
  pub fn find(current: &SessionSnapshot<SelectedLevel>) -> Option<Arc<Ltx>> {
    current.parts.get::<Self>()?.ok()
  }

  /// Returns `parts` with the sections read at open from `inputs`.
  pub(crate) fn with(parts: SessionParts, sections: XrfResult<Arc<Ltx>>, inputs: XrayInputRecord) -> SessionParts {
    parts.with::<Self>(sections, inputs)
  }

  /// Reads the sections the level's spawned objects name, plus [`XrayReducedTextures::SECTION`], from the resolved
  /// configs.
  ///
  /// # Errors
  ///
  /// Returns an error when the configs cannot be read.
  pub(crate) fn read(
    source: &LevelSource,
    search: &XraySearch,
    configs: &LevelConfigs,
    spawn: &LevelSpawn,
  ) -> XrfResult<Arc<Ltx>> {
    Ok(Self::keep(source, &Self::resolve(source, search, configs)?, spawn))
  }

  /// Resolves `system.ltx` with includes merged and parents resolved, in the level's dialect. It does not need the
  /// spawn, so an open reads it in parallel as its longest read.
  ///
  /// # Errors
  ///
  /// Returns an error when the configs cannot be read.
  pub(crate) fn resolve(
    source: &LevelSource,
    search: &XraySearch,
    configs: &LevelConfigs,
  ) -> XrfResult<ResolvedConfigs> {
    let started: Instant = Instant::now();
    let resolution: Arc<LtxResolution> = configs.open(search)?.system_ltx().map_err(|error| {
      XrfError::invalid(format!(
        "Failed to read 'system.ltx' for {}: {error}",
        source.get_label()
      ))
    })?;

    Ok(ResolvedConfigs {
      resolution,
      read_in: started.elapsed(),
    })
  }

  /// Keeps the sections `spawn`'s objects name, plus [`XrayReducedTextures::SECTION`], from `resolved`.
  pub(crate) fn keep(source: &LevelSource, resolved: &ResolvedConfigs, spawn: &LevelSpawn) -> Arc<Ltx> {
    let sections: &Ltx = &resolved.resolution.ltx;
    let names: BTreeSet<&str> = spawn
      .objects
      .iter()
      .map(|object| object.header.section.as_str())
      .chain([XrayReducedTextures::SECTION])
      .collect();
    let mut kept: Ltx = Ltx::new();
    let mut missing: Vec<&str> = Vec::new();

    for name in names {
      match sections.section(name) {
        Some(section) => {
          kept.entry(name.to_owned()).or_insert_with(|| section.clone());
        }
        // A game whose configs reduce no texture is not missing anything.
        None if name == XrayReducedTextures::SECTION => {}
        None => missing.push(name),
      }
    }

    LevelReport::sections(source, kept.len(), sections.len(), resolved.read_in);
    LevelReport::missing_sections_named(source, &missing);

    Arc::new(kept)
  }
}
