use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

use xrf_error::{XrfError, XrfResult};
use xrf_material::{XraySurfaceDescriptor, XraySurfaceResolver, XrayTextureScope};
use xrf_ogf::OgfFile;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayLogicalPath, XraySearch};
use xrf_visual::{
  VisualDependencies, VisualDescription, VisualMotions, VisualPackage, VisualPacker, VisualRestPose, VisualSkeleton,
  VisualSurfaces,
};

use crate::parts::LevelTextureReference;
use crate::report::LevelReport;
use crate::visuals::spawn_visual_key::SpawnVisualKey;
use crate::visuals::{SpawnVisual, SpawnVisuals};

/// Reads spawned objects' visuals through one search into a session's [`SpawnVisuals`], opening the shader library
/// once, and only when a visual is read.
pub struct SpawnVisualReader {
  visuals: Arc<SpawnVisuals>,
  search: XraySearch,
  /// The level's own directory, the engine's `$level$`, holding its compiled breakables; none for a scene.
  level: Option<XrayLogicalPath>,
  scope: XrayTextureScope,
  /// Opened on the first read, which may run on a pool worker.
  resolver: OnceLock<XraySurfaceResolver>,
}

impl SpawnVisualReader {
  /// The cycle a lamp plays from spawn (`CHangingLamp::net_Spawn`); its first frame is the rest pose.
  const IDLE_MOTION: &'static str = "idle";

  /// A reader into `visuals`, resolving textures in `scope` and finding visuals in the shared meshes alone until
  /// [`Self::beside`] names a level's directory.
  pub fn new(visuals: Arc<SpawnVisuals>, search: XraySearch, scope: XrayTextureScope) -> Self {
    Self {
      visuals,
      search,
      level: None,
      scope,
      resolver: OnceLock::new(),
    }
  }

  /// The same reader looking in the level directory `level` first, as the engine does.
  pub(crate) fn beside(self, level: Option<XrayLogicalPath>) -> Self {
    Self { level, ..self }
  }

  /// A spawned object's visual, read and packed on first ask and kept, posed by its `idle` cycle's first frame.
  ///
  /// # Errors
  ///
  /// Returns why it cannot be read; the failure is reported once and kept, not retried.
  pub fn get(&self, name: &str) -> XrfResult<Arc<SpawnVisual>> {
    self.get_posed(name, Self::IDLE_MOTION)
  }

  /// A spawned object's visual posed by the first frame of `motion`, else by its bind pose, said once a visual and
  /// motion; read and packed on first ask and kept apart from the same visual posed by another motion.
  ///
  /// # Errors
  ///
  /// Returns why it cannot be read; the failure is reported once and kept, not retried.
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

  /// Whether [`Self::get`] would find a file for `name`, without reading it.
  pub fn is_found(&self, name: &str) -> bool {
    self.find_asset(name).is_ok()
  }

  /// Whether the file found for `name` reads and holds geometry [`Self::get`] packs, decided from the parsed file, which
  /// the read shares, without packing it. A visual of static vertices alone packs to nothing.
  pub fn is_drawable(&self, name: &str) -> bool {
    self
      .read_file(name)
      .is_ok_and(|file| VisualPacker::holds_skinned_vertices(&file))
  }

  fn read(&self, name: &str, motion: &str) -> XrfResult<SpawnVisual> {
    let search: &XraySearch = &self.search;
    let file: Arc<OgfFile> = self
      .read_file(name)
      .map_err(|error| XrfError::new_read_error(format!("Failed to read visual '{name}': {error}")))?;
    let package: VisualPackage = VisualPacker::pack(&file);

    // Drawn as nothing, it would stand where its spawn point's icon is: a load failure says why instead.
    if package.description.computed_bounds.is_none() {
      return Err(XrfError::new_asset_error(format!(
        "Visual '{name}' packs no geometry: {}",
        Self::describe_skips(&package)
      )));
    }
    let rest: Option<Arc<VisualRestPose>> =
      Self::find_rest_pose(search, name, motion, &file, &package.description).map(Arc::new);
    let resolver: &XraySurfaceResolver = self
      .resolver
      .get_or_init(|| XraySurfaceResolver::open(search, self.scope.clone()));
    let surfaces: Vec<XraySurfaceDescriptor> = VisualSurfaces::describe(resolver, &package.description);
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

  /// The visual's file, parsed through the search's cache, shared with other levels, scenes and the model viewer.
  fn read_file(&self, name: &str) -> XrfResult<Arc<OgfFile>> {
    let asset: XrayAsset = self.find_asset(name)?;

    self.search.read_parsed(&asset, OgfFile::read_from_bytes)
  }

  /// `CModelPool::Instance_Load`: the level directory first, then the shared meshes; a name no level path can spell
  /// goes to the shared meshes alone, as a texture's does.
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
        .ok_or_else(|| XrfError::new_asset_error(format!("'{name}' resolves to no model in the mounted roots"))),
    }
  }

  /// Why the pieces of a visual that packed nothing were skipped, each reason once.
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

  /// `PlayCycle(motion)` then `CalculateBones`: the cycle's first frame, else the bind pose.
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
