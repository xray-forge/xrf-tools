use std::path::PathBuf;
use std::time::SystemTime;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};

use crate::shader::embedded_shaders::EmbeddedShaders;
use crate::shader::shader_composer::ShaderComposer;

/// Modules that need a device feature, each with the module composed in its place on a device without it. A fallback
/// declares the same functions and does nothing.
const FALLBACKS: &[(&str, wgpu::Features, &str)] = &[(
  "common/scene_trace",
  wgpu::Features::EXPERIMENTAL_RAY_QUERY,
  "common/scene_trace_none",
)];

/// WGSL modules of the renderer, with the application's overrides on top. A release build embeds them; a debug build
/// reads the crate's `shaders/` directory, so an edited file is used after the next reload.
#[derive(Clone, Debug)]
pub(crate) struct ShaderLibrary {
  modules: BTreeMap<&'static str, String>,
  /// Modification time of each module's file, for a debug build's reload.
  stamps: BTreeMap<&'static str, Option<SystemTime>>,
  /// Application sources that replace the modules of the same names.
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
  /// Returns the library with `overrides` set (`set_overrides`).
  pub(crate) fn with_overrides(mut self, overrides: BTreeMap<String, String>) -> Self {
    self.set_overrides(overrides);
    self
  }

  /// Returns the names of every module.
  #[cfg(test)]
  pub(crate) fn list_modules(&self) -> impl Iterator<Item = &'static str> + '_ {
    self.modules.keys().copied()
  }

  /// Composes a module as for a device with every feature.
  ///
  /// # Errors
  ///
  /// Returns an error for an unknown module or import.
  #[cfg(test)]
  pub(crate) fn compose(&self, entry: &str) -> XrfResult<String> {
    self.compose_for(entry, wgpu::Features::all())
  }

  /// Composes a module and its imports for a device with `features`, using the overrides, and fallbacks for features
  /// the device lacks.
  ///
  /// # Errors
  ///
  /// Returns an error for an unknown module or import.
  pub(crate) fn compose_for(&self, entry: &str, features: wgpu::Features) -> XrfResult<String> {
    ShaderComposer::compose(entry, &|name: &str| self.read(Self::resolve(name, features), true))
  }

  /// Composes a module as `compose_for` does, without the overrides.
  ///
  /// # Errors
  ///
  /// Returns an error for an unknown module or import.
  pub(crate) fn compose_shipped_for(&self, entry: &str, features: wgpu::Features) -> XrfResult<String> {
    ShaderComposer::compose(entry, &|name: &str| self.read(Self::resolve(name, features), false))
  }

  /// Returns the overridden modules `entry` is composed from on a device with `features`, itself included.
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

  /// Replaces the overrides with `overrides` and returns the modules whose source changed.
  ///
  /// An unknown name is skipped with a warning. An override with the same text as its embedded module is skipped too,
  /// so the module stays the renderer's own.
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

  /// Returns the crate's `shaders` directory, which a debug build reads the sources from.
  pub(crate) fn get_source_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shaders")
  }

  /// Returns the modules composed from any of `changed`, themselves included, whose pipelines are then stale.
  ///
  /// A changed fallback counts for the module it replaces. A module that no longer composes counts as stale, so
  /// rebuilding its pipelines reports the error.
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

  /// Rereads every module whose file changed since the last read and returns those whose text did; debug builds only.
  pub(crate) fn reload(&mut self) -> Vec<&'static str> {
    if !cfg!(debug_assertions) {
      return Vec::new();
    }

    let root: PathBuf = Self::get_source_root();
    let mut changed: Vec<&'static str> = Vec::new();

    for name in EmbeddedShaders::list_names() {
      let path: PathBuf = EmbeddedShaders::get_file(&root, name);
      let stamp: Option<SystemTime> = xrf_fs::metadata(&path).and_then(|it| it.modified()).ok();

      if self.stamps.get(name) == Some(&stamp) {
        continue;
      }

      // A file an editor holds mid-save keeps its old stamp and is read next time.
      let Ok(source) = xrf_fs::read_to_string(&path) else {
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

  /// Returns the module composed for `name` on a device with `features`: itself, or its fallback when a feature is
  /// missing.
  fn resolve(name: &str, features: wgpu::Features) -> &str {
    FALLBACKS
      .iter()
      .find(|(module, needed, _)| *module == name && !features.contains(*needed))
      .map_or(name, |(_, _, fallback)| fallback)
  }

  /// Returns whether two texts are the same apart from line endings.
  fn is_same_text(left: &str, right: &str) -> bool {
    left.lines().eq(right.lines())
  }

  /// Returns the source of module `name`, or its override when `is_overridden` and one is set.
  fn read(&self, name: &str, is_overridden: bool) -> XrfResult<&str> {
    is_overridden
      .then(|| self.overrides.get(name))
      .flatten()
      .or_else(|| self.modules.get(name))
      .map(String::as_str)
      .ok_or_else(|| XrfError::not_found(format!("No shader module '{name}'")))
  }
}
