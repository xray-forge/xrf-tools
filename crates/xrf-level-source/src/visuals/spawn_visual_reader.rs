use std::sync::{Arc, OnceLock};

use xray_ogf::{OgfFile, OgfHeaderChunk, OgfSkeleton};
use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_material_xray_import::XraySurfaceResolver;
use xrf_math::Aabb;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayLogicalPath, XraySearch};
use xrf_visual::{
  AnimatedSkeleton, VisualDependencies, VisualDescription, VisualMotions, VisualPackage, VisualPacker, VisualRestPose,
  VisualSkeleton,
};

use crate::parts::LevelTextureReference;
use crate::report::LevelReport;
use crate::visuals::spawn_visual_key::SpawnVisualKey;
use crate::visuals::{SpawnVisual, SpawnVisuals};

/// Reads spawned visuals through one search into a session's [`SpawnVisuals`], opening the shader library lazily.
pub struct SpawnVisualReader {
  visuals: Arc<SpawnVisuals>,
  search: XraySearch,
  /// Level directory (`$level$`) holding compiled breakables; `None` for a scene.
  level: Option<XrayLogicalPath>,
  scope: XrayTextureScope,
  /// Shader resolver, opened on first read, possibly on a pool worker.
  resolver: OnceLock<XraySurfaceResolver>,
}

impl SpawnVisualReader {
  /// Cycle a lamp plays from spawn (`CHangingLamp::net_Spawn`); its first frame is the rest pose.
  const IDLE_MOTION: &'static str = "idle";

  /// Creates a reader into `visuals` that resolves textures in `scope` and searches only shared meshes until
  /// `Self::beside` sets a level directory.
  pub fn new(visuals: Arc<SpawnVisuals>, search: XraySearch, scope: XrayTextureScope) -> Self {
    Self {
      visuals,
      search,
      level: None,
      scope,
      resolver: OnceLock::new(),
    }
  }

  /// Returns the reader searching level directory `level` first, as the engine does.
  pub(crate) fn beside(self, level: Option<XrayLogicalPath>) -> Self {
    Self { level, ..self }
  }

  /// Returns a spawned visual posed by the first frame of its `idle` cycle, read and packed on first request and kept.
  ///
  /// # Errors
  ///
  /// Returns the read error, logged once and kept without a retry.
  pub fn get(&self, name: &str) -> XrfResult<Arc<SpawnVisual>> {
    self.get_posed(name, Self::IDLE_MOTION)
  }

  /// Returns a spawned visual posed by the first frame of `motion`, read on first request and kept per motion. A motion
  /// that gives no pose leaves the bind pose, logged once.
  ///
  /// # Errors
  ///
  /// Returns the read error, logged once and kept without a retry.
  pub fn get_posed(&self, name: &str, motion: &str) -> XrfResult<Arc<SpawnVisual>> {
    let key: SpawnVisualKey = SpawnVisualKey {
      name: name.to_owned(),
      motion: motion.to_owned(),
    };

    self.visuals.get_or_read(key, || {
      self
        .read(name, motion)
        .map(Arc::new)
        .inspect_err(|error| LevelReport::undrawn_visual(name, error))
    })
  }

  /// Returns the skeleton `name` plays motions on. The animation files it names are parsed once through the search's
  /// cache.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be read or has no bind pose.
  pub fn read_skeleton(&self, name: &str) -> XrfResult<AnimatedSkeleton> {
    // Reads only the skeleton's chunks, since parsing the meshes too is far slower.
    let skeleton: Arc<OgfSkeleton> = self
      .find_asset(name)
      .and_then(|asset| self.search.read_parsed(&asset, OgfSkeleton::read_from_bytes))
      .map_err(|error| XrfError::invalid(format!("Failed to read visual '{name}': {error}")))?;
    let motions: VisualMotions = VisualMotions::of_skeleton(&skeleton)
      .ok_or_else(|| XrfError::not_found(format!("Visual '{name}' carries no bind pose to animate")))?;
    let dependencies: VisualDependencies = VisualDependencies::resolve_motions(&skeleton, &self.search);

    motions.read_skeleton(&self.search, &dependencies)
  }

  /// Returns whether [`Self::get`] would find a file for `name`, without reading it.
  pub fn is_found(&self, name: &str) -> bool {
    self.find_asset(name).is_ok()
  }

  /// Returns whether `name`'s file parses and holds geometry [`Self::get`] can pack, without packing it. Static
  /// vertices alone pack to nothing.
  pub fn is_drawable(&self, name: &str) -> bool {
    self
      .read_file(name)
      .is_ok_and(|file| VisualPacker::holds_skinned_vertices(&file))
  }

  fn read(&self, name: &str, motion: &str) -> XrfResult<SpawnVisual> {
    let search: &XraySearch = &self.search;
    let file: Arc<OgfFile> = self
      .read_file(name)
      .map_err(|error| XrfError::invalid(format!("Failed to read visual '{name}': {error}")))?;
    let package: VisualPackage = VisualPacker::pack(&file);

    // A visual that draws nothing fails with the reason, rather than replacing its spawn point's icon with nothing.
    if package.description.computed_bounds.is_none() {
      return Err(XrfError::invalid(format!(
        "Visual '{name}' packs no geometry: {}",
        Self::describe_skips(&package)
      )));
    }
    let rest: Option<Arc<VisualRestPose>> =
      Self::find_rest_pose(search, name, motion, &file, &package.description).map(Arc::new);
    let resolver: &XraySurfaceResolver = self
      .resolver
      .get_or_init(|| XraySurfaceResolver::open(search, self.scope.clone()));
    let surfaces: Vec<XraySurfaceDescriptor> = package
      .description
      .submeshes
      .iter()
      .map(|submesh| resolver.describe_submesh(submesh.shader_name.as_deref(), submesh.texture_name.as_deref()))
      .collect();
    let references: BTreeSet<String> = package
      .description
      .submeshes
      .iter()
      .filter_map(|submesh| submesh.texture_name.clone())
      .filter(|reference| !reference.is_empty())
      .collect();

    Ok(SpawnVisual {
      // Resolved as level surfaces are, so a model shades with its base's bump pair and detail.
      textures: LevelTextureReference::resolve_bound(references, &surfaces, search, &self.scope),
      package,
      rest,
      surfaces,
    })
  }

  /// Reads the bounding box from `name`'s header, without reading the rest.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be found or whose header cannot be read.
  pub fn read_bounds(&self, name: &str) -> XrfResult<Aabb> {
    self
      .find_asset(name)
      .and_then(|asset| self.search.read_parsed(&asset, OgfHeaderChunk::read_from_bytes))
      .map(|header| header.bounding_box)
      .map_err(|error| XrfError::invalid(format!("Failed to read visual '{name}': {error}")))
  }

  /// Reads the visual's file through the search's shared cache.
  fn read_file(&self, name: &str) -> XrfResult<Arc<OgfFile>> {
    let asset: XrayAsset = self.find_asset(name)?;

    self.search.read_parsed(&asset, OgfFile::read_from_bytes)
  }

  /// Finds a visual as `CModelPool::Instance_Load` does: in the level directory, then in the shared meshes. A name that
  /// is no valid level path is searched only in the shared meshes.
  fn find_asset(&self, name: &str) -> XrfResult<XrayAsset> {
    let beside: Option<XrayAsset> = self
      .level
      .as_ref()
      .and_then(|level| self.search.find_beside(level, XrayAssetType::Ogf, name).ok().flatten());

    match beside {
      Some(asset) => Ok(asset),
      None => self
        .search
        .resolve(XrayAssetType::Ogf, name)?
        .into_asset()
        .ok_or_else(|| XrfError::invalid(format!("'{name}' resolves to no model in the mounted roots"))),
    }
  }

  /// Lists why a visual's pieces were not packed, each reason once.
  fn describe_skips(package: &VisualPackage) -> String {
    let reasons: BTreeSet<&str> = package
      .description
      .submeshes
      .iter()
      .filter_map(|submesh| submesh.skipped().map(|(_, reason)| reason))
      .collect();

    if reasons.is_empty() {
      String::from("it holds no piece")
    } else {
      reasons.into_iter().collect::<Vec<&str>>().join("; ")
    }
  }

  /// Finds the rest pose as `PlayCycle(motion)` then `CalculateBones` do: the cycle's first frame, else the bind pose.
  fn find_rest_pose(
    search: &XraySearch,
    name: &str,
    motion: &str,
    file: &OgfFile,
    description: &VisualDescription,
  ) -> Option<VisualRestPose> {
    let motions: VisualMotions = VisualMotions::of(file)?;
    let names: Vec<String> = motions.bones.iter().map(|bone| bone.name.clone()).collect();
    let dependencies: VisualDependencies = VisualDependencies::resolve(description, search);

    match motions.bake_named(search, &dependencies, motion) {
      Ok(baked) => VisualRestPose::of_floats(names, &baked.transforms).or_else(|| {
        LevelReport::empty_rest_motion(name, motion);

        VisualSkeleton::get_rest_pose(file)
      }),
      Err(error) => {
        LevelReport::bind_rest_pose(name, &error);

        VisualSkeleton::get_rest_pose(file)
      }
    }
  }
}
