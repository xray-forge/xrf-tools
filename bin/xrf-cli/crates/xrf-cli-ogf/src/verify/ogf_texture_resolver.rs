//! Resolves and inspects the textures that OGF visuals reference.
//!
//! Each reference is searched in the visual's implied X-Ray root, then in the further roots the caller names. A mod
//! tree ships changed meshes without the textures they share with the base game, so swept alone it reports most
//! references as missing.

use std::path::{Path, PathBuf};

use xrf_collections::HashMap;
use xrf_dds::{DdsFile, DdsMetadata};
use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_vfs::{XrayAssetType, XrayResolution, XrayRootProbe, XraySearch, XraySearchPlan};

use crate::verify::texture_resolution::TextureResolution;

/// Texture resolver that caches mounted searches and DDS header results, failures included, across a sweep.
#[derive(Default)]
pub(crate) struct OgfTextureResolver {
  /// Roots searched after the visual's own, in the caller's order.
  roots: Vec<PathBuf>,
  /// Implied root of each directory of visuals, or `None` when it implies none.
  ///
  /// Cached because probing checks every ancestor on disk.
  implied_roots: HashMap<PathBuf, Option<PathBuf>>,
  /// Search over each implied root, or the reason it could not be opened.
  searches: HashMap<PathBuf, Result<XraySearch, String>>,
  headers: HashMap<PathBuf, Result<(String, DdsMetadata), String>>,
}

impl OgfTextureResolver {
  /// Name of the visual's own tree in a report's search paths.
  const VISUAL_ROOT_STEP: &'static str = "visual root";

  /// Creates a resolver that searches the visual's own tree, then each named root, as the engine does.
  pub(crate) fn new(roots: Vec<PathBuf>) -> Self {
    Self {
      roots,
      ..Default::default()
    }
  }

  /// Plans every named root before the sweep, so a bad root fails once instead of turning every reference into a miss.
  ///
  /// # Errors
  ///
  /// Returns an error for the first root that cannot be planned.
  pub(crate) fn check_roots(roots: &[PathBuf]) -> XrfResult {
    for root in roots {
      XraySearchPlan::new().with_root(root.display().to_string(), root)?;
    }

    Ok(())
  }

  pub(crate) fn resolve(&mut self, visual: &Path, reference: &str) -> TextureResolution {
    let Some(root) = self.get_implied_root(visual) else {
      return TextureResolution::NoRoot;
    };

    let resolution: XrayResolution = match self.locate(&root, reference) {
      Ok(resolution) => resolution,
      Err(unresolved) => return *unresolved,
    };

    let search_path: String = resolution.get_search_path().unwrap_or_default().to_string();

    let Some(asset) = resolution.get_asset() else {
      return TextureResolution::Missing {
        sources: match resolution {
          XrayResolution::Missing { roots } => roots,
          _ => vec![root.display().to_string()],
        },
      };
    };

    let Some(path) = asset.to_physical_path() else {
      return TextureResolution::Located { search_path };
    };

    match self.header(&path) {
      Ok((format, metadata)) => TextureResolution::Resolved {
        search_path,
        format,
        metadata,
      },
      Err(reason) => TextureResolution::Unreadable { path, reason },
    }
  }

  /// Returns the root implied by the visual's directory, probed once per directory.
  fn get_implied_root(&mut self, visual: &Path) -> Option<PathBuf> {
    let Some(directory) = visual.parent() else {
      return XrayRootProbe::implied_root(visual);
    };

    self
      .implied_roots
      .entry(directory.to_path_buf())
      .or_insert_with(|| XrayRootProbe::implied_root(visual))
      .clone()
  }

  /// Resolves a reference in the visual's own tree, then in the named roots.
  ///
  /// Named roots open in `Auto` mode, so an installation brings its archives. A texture found in an archive is located
  /// but not inspected, because its 148-byte header would cost decompressing the whole entry.
  ///
  /// Returns the resolution, or the final [`TextureResolution`] when the root cannot be searched or the reference is
  /// refused.
  fn locate(&mut self, root: &Path, reference: &str) -> Result<XrayResolution, Box<TextureResolution>> {
    let roots: &[PathBuf] = &self.roots;
    let search: &XraySearch = self
      .searches
      .entry(root.to_path_buf())
      .or_insert_with(|| Self::open_search(root, roots))
      .as_ref()
      .map_err(|reason| {
        Box::new(TextureResolution::RootUnreadable {
          root: root.to_path_buf(),
          reason: reason.clone(),
        })
      })?;

    search.resolve(XrayAssetType::Dds, reference).map_err(|error| {
      Box::new(TextureResolution::Rejected {
        reason: error.to_string(),
      })
    })
  }

  /// Opens the search over `root`, then each named root, or returns the reason it could not be opened.
  fn open_search(root: &Path, roots: &[PathBuf]) -> Result<XraySearch, String> {
    let mut plan: XraySearchPlan = XraySearchPlan::new()
      .with_root(Self::VISUAL_ROOT_STEP, root)
      .map_err(|error| format!("Failed to plan root {}: {error}", format_path(root)))?;

    for named in roots {
      plan = plan
        .with_root(named.display().to_string(), named)
        .map_err(|error| format!("Failed to plan root {}: {error}", format_path(named)))?;
    }

    plan
      .open()
      .map_err(|error| format!("Failed to mount root {}: {error}", format_path(root)))
  }

  /// Returns the cached DDS header of a texture, by value so it holds no borrow of the resolver.
  fn header(&mut self, path: &Path) -> Result<(String, DdsMetadata), String> {
    self
      .headers
      .entry(path.to_path_buf())
      .or_insert_with(|| {
        DdsFile::read_metadata_from_path(path)
          .map(|metadata| (metadata.get_format_label(), metadata))
          .map_err(String::from)
      })
      .clone()
  }

  /// Returns the number of distinct texture files the sweep inspected.
  pub(crate) fn distinct_textures(&self) -> usize {
    self.headers.len()
  }
}
