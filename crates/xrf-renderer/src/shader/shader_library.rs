use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::SystemTime;

use xrf_error::{XrfError, XrfResult};

use crate::shader::embedded_shaders::EmbeddedShaders;
use crate::shader::shader_composer::ShaderComposer;

/// Modules that need a device feature, each with the module a device without it composes in its place: the same
/// functions over nothing, so a pass importing one draws on every device and does more where the feature is.
const FALLBACKS: &[(&str, wgpu::Features, &str)] = &[(
  "common/scene_trace",
  wgpu::Features::EXPERIMENTAL_RAY_QUERY,
  "common/scene_trace_none",
)];

/// The renderer's WGSL modules: embedded in a release build, read from the crate's `shaders/` directory in a debug
/// one so an edited file is drawn with on the next reload, with the application's overrides composed over them.
#[derive(Clone, Debug)]
pub(crate) struct ShaderLibrary {
  modules: BTreeMap<&'static str, String>,
  /// When each module's file last changed, for a debug build's reload.
  stamps: BTreeMap<&'static str, Option<SystemTime>>,
  /// Sources the application draws with in place of modules of the same names.
  overrides: BTreeMap<&'static str, String>,
}

impl Default for ShaderLibrary {
  fn default() -> Self {
    let mut library: Self = Self {
      modules: EmbeddedShaders::list()
        .iter()
        .map(|(name, source)| (*name, source.to_string()))
        .collect(),
      stamps: BTreeMap::new(),
      overrides: BTreeMap::new(),
    };

    if cfg!(debug_assertions) {
      library.reload();
    }

    library
  }
}

impl ShaderLibrary {
  /// The library drawing with `overrides` (`set_overrides`).
  pub(crate) fn with_overrides(mut self, overrides: BTreeMap<String, String>) -> Self {
    self.set_overrides(overrides);
    self
  }

  /// The names of every module.
  #[cfg(test)]
  pub(crate) fn list_modules(&self) -> impl Iterator<Item = &'static str> + '_ {
    self.modules.keys().copied()
  }

  /// A module with its imports inlined, every feature taken as there.
  ///
  /// # Errors
  ///
  /// Returns an error for an unknown module or import.
  #[cfg(test)]
  pub(crate) fn compose(&self, entry: &str) -> XrfResult<String> {
    self.compose_for(entry, wgpu::Features::all())
  }

  /// A module with its imports inlined for a device with `features`, overrides composed in: an import needing a
  /// feature the device lacks composed as its fallback.
  ///
  /// # Errors
  ///
  /// Returns an error for an unknown module or import.
  pub(crate) fn compose_for(&self, entry: &str, features: wgpu::Features) -> XrfResult<String> {
    ShaderComposer::compose(entry, &|name: &str| self.read(Self::resolve(name, features), true))
  }

  /// `compose_for` with every override left out.
  ///
  /// # Errors
  ///
  /// Returns an error for an unknown module or import.
  pub(crate) fn compose_shipped_for(&self, entry: &str, features: wgpu::Features) -> XrfResult<String> {
    ShaderComposer::compose(entry, &|name: &str| self.read(Self::resolve(name, features), false))
  }

  /// The overridden modules `entry` composes from for a device with `features`, itself included.
  pub(crate) fn list_overrides_for(&self, entry: &str, features: wgpu::Features) -> Vec<String> {
    if self.overrides.is_empty() {
      return Vec::new();
    }

    ShaderComposer::list_modules(entry, &|name: &str| self.read(Self::resolve(name, features), true))
      .map(|used| {
        used
          .into_iter()
          .filter(|module| self.overrides.contains_key(module.as_str()))
          .collect()
      })
      .unwrap_or_default()
  }

  /// Draws with `overrides` in place of the modules of the same names, replacing those set before; answers the modules
  /// whose source changed. A name of no module is warned of and left out, and an override the same as its embedded
  /// module, as the shipped sources are, is left out so the module stays the renderer's own.
  pub(crate) fn set_overrides(&mut self, overrides: BTreeMap<String, String>) -> Vec<&'static str> {
    let mut next: BTreeMap<&'static str, String> = BTreeMap::new();

    for (name, source) in overrides {
      match EmbeddedShaders::list().iter().find(|(module, _)| *module == name) {
        Some((module, embedded)) if !Self::is_same_text(&source, embedded) => {
          next.insert(*module, source);
        }
        Some(_) => {}
        None => log::warn!("The shader override '{name}' names no module the renderer has, so it is left out"),
      }
    }

    let changed: Vec<&'static str> = self
      .overrides
      .keys()
      .chain(next.keys())
      .copied()
      .collect::<BTreeSet<&'static str>>()
      .into_iter()
      .filter(|module| self.overrides.get(module) != next.get(module))
      .collect();

    if !next.is_empty() {
      log::info!("Drawing with {} shader overrides", next.len());
    }

    self.overrides = next;

    changed
  }

  /// Where a debug build reads the modules' sources from: the crate's own `shaders` folder.
  pub(crate) fn get_source_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shaders")
  }

  /// The modules that compose from any of `changed`, themselves included: those whose pipelines a reload of them
  /// stales. A changed fallback stands for the module it replaces too; a module that no longer composes is taken as
  /// stale, so its pipelines are asked again and report why.
  pub(crate) fn list_dependents(&self, changed: &[&str]) -> Vec<&'static str> {
    let changed: BTreeSet<&str> = changed
      .iter()
      .copied()
      .chain(
        FALLBACKS
          .iter()
          .filter(|(_, _, fallback)| changed.contains(fallback))
          .map(|(module, _, _)| *module),
      )
      .collect();
    let read = |module: &str| self.read(module, true);

    self
      .modules
      .keys()
      .copied()
      .filter(|name| {
        ShaderComposer::list_modules(name, &read)
          .map_or(true, |used| used.iter().any(|module| changed.contains(module.as_str())))
      })
      .collect()
  }

  /// Reads again every module whose file changed since it was last read, in a debug build; answers which did.
  pub(crate) fn reload(&mut self) -> Vec<&'static str> {
    if !cfg!(debug_assertions) {
      return Vec::new();
    }

    let root: PathBuf = Self::get_source_root();
    let mut changed: Vec<&'static str> = Vec::new();

    for (name, _) in EmbeddedShaders::list() {
      let path: PathBuf = EmbeddedShaders::get_file(&root, name);
      let stamp: Option<SystemTime> = std::fs::metadata(&path).and_then(|it| it.modified()).ok();

      if self.stamps.get(name) == Some(&stamp) {
        continue;
      }

      // A file an editor holds mid-save is read again next time, its stamp not yet taken.
      let Ok(source) = std::fs::read_to_string(&path) else {
        continue;
      };

      self.stamps.insert(name, stamp);

      if self.modules.get(name) != Some(&source) {
        log::info!("Shader module '{name}' changed on disk");
        self.modules.insert(name, source);
        changed.push(name);
      }
    }

    changed
  }

  /// The module a device with `features` composes for `name`: its fallback where it needs a feature the device lacks.
  fn resolve(name: &str, features: wgpu::Features) -> &str {
    FALLBACKS
      .iter()
      .find(|(module, needed, _)| *module == name && !features.contains(*needed))
      .map_or(name, |(_, _, fallback)| fallback)
  }

  /// Whether `left` and `right` are the same text, whatever their line endings.
  fn is_same_text(left: &str, right: &str) -> bool {
    left.lines().eq(right.lines())
  }

  /// Module `name`'s source, its override where `is_overridden` and one is set.
  fn read(&self, name: &str, is_overridden: bool) -> XrfResult<&str> {
    is_overridden
      .then(|| self.overrides.get(name))
      .flatten()
      .or_else(|| self.modules.get(name))
      .map(String::as_str)
      .ok_or_else(|| XrfError::new_not_found_error(format!("No shader module '{name}'")))
  }
}
