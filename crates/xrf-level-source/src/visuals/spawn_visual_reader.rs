use std::fmt::Display;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use xray_ogf::{OgfFile, OgfHeaderChunk, OgfSkeleton};
use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::{GltfFile, GltfFormat};
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_material_xray_import::XraySurfaceResolver;
use xrf_math::Aabb;
use xrf_vfs::{XrayAsset, XrayAssetRules, XrayAssetType, XrayLogicalPath, XraySearch};
use xrf_visual::{
  AnimatedSkeleton, VisualDependencies, VisualDescription, VisualMotions, VisualPackage, VisualPacker, VisualRestPose,
  VisualSkeleton,
};

use crate::parts::LevelTextureReference;
use crate::report::LevelReport;
use crate::visuals::authored_model::AuthoredModel;
use crate::visuals::placeholder_visual::PlaceholderVisual;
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

  /// Returns the skeleton `name` plays motions on: those of the animation files an `.ogf` names, parsed once through the
  /// search's cache, or the clips in a glTF model's own file.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be read or has no bind pose.
  pub fn read_skeleton(&self, name: &str) -> XrfResult<AnimatedSkeleton> {
    let asset: XrayAsset = self.find_asset(name).map_err(|error| Self::refuse(name, &error))?;

    if Self::is_gltf(&asset) {
      let skeleton: AnimatedSkeleton = self
        .read_gltf(&asset)
        .and_then(AuthoredModel::read_skeleton)
        .map_err(|error| Self::refuse(name, &error))?;

      if skeleton.count_bones() == 0 {
        return Err(Self::refuse(name, &"it carries no bones to animate"));
      }

      return Ok(skeleton);
    }

    // Reads only the skeleton's chunks, since parsing the meshes too is far slower.
    let skeleton: Arc<OgfSkeleton> = self
      .search
      .read_parsed(&asset, OgfSkeleton::read_from_bytes)
      .map_err(|error| Self::refuse(name, &error))?;
    let motions: VisualMotions = VisualMotions::of_skeleton(&skeleton)
      .ok_or_else(|| XrfError::not_found(format!("Visual '{name}' carries no bind pose to animate")))?;
    let dependencies: VisualDependencies = VisualDependencies::resolve_motions(&skeleton, &self.search);

    motions.read_skeleton(&self.search, &dependencies)
  }

  /// Returns whether [`Self::get`] would find a file for `name`, without reading it.
  pub fn is_found(&self, name: &str) -> bool {
    self.find_asset(name).is_ok()
  }

  /// Returns whether `name`'s file holds geometry [`Self::get`] can pack, without packing it. Static vertices alone of an
  /// `.ogf` pack to nothing. A glTF model is always drawn, as a placeholder when it is refused.
  pub fn is_drawable(&self, name: &str) -> bool {
    self.find_asset(name).is_ok_and(|asset| {
      Self::is_gltf(&asset)
        || self
          .read_file(&asset)
          .is_ok_and(|file| VisualPacker::holds_skinned_vertices(&file))
    })
  }

  fn read(&self, name: &str, motion: &str) -> XrfResult<SpawnVisual> {
    let asset: XrayAsset = self.find_asset(name).map_err(|error| Self::refuse(name, &error))?;

    if Self::is_gltf(&asset) {
      return Ok(self.read_authored(name, &asset, motion).unwrap_or_else(|error| {
        LevelReport::refused_visual(name, &error);

        SpawnVisual {
          refusal: Some(Self::refuse(name, &error)),
          ..self.dress(PlaceholderVisual::pack(), None)
        }
      }));
    }

    let file: Arc<OgfFile> = self.read_file(&asset).map_err(|error| Self::refuse(name, &error))?;
    let package: VisualPackage = VisualPacker::pack(&file);

    // A visual that draws nothing fails with the reason, rather than replacing its spawn point's icon with nothing.
    if package.description.computed_bounds.is_none() {
      return Err(XrfError::invalid(format!(
        "Visual '{name}' packs no geometry: {}",
        Self::describe_skips(&package)
      )));
    }

    let rest: Option<VisualRestPose> = Self::find_rest_pose(&self.search, name, motion, &file, &package.description);

    Ok(self.dress(package, rest))
  }

  /// Reads an authored model, posed by the first frame of `motion`.
  fn read_authored(&self, name: &str, asset: &XrayAsset, motion: &str) -> XrfResult<SpawnVisual> {
    let AuthoredModel { package, skeleton, .. } = AuthoredModel::read(self.read_gltf(asset)?)?;
    let rest: Option<VisualRestPose> = skeleton.pose_start(motion).or_else(|| {
      VisualSkeleton::get_rest_pose(&package.description.bones)
        .inspect(|_| LevelReport::empty_rest_motion(name, motion))
    });

    Ok(self.dress(package, rest))
  }

  /// Finds the surfaces and textures of a packed visual.
  fn dress(&self, package: VisualPackage, rest: Option<VisualRestPose>) -> SpawnVisual {
    let search: &XraySearch = &self.search;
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

    SpawnVisual {
      // Resolved as level surfaces are, so a model shades with its base's bump pair and detail.
      textures: LevelTextureReference::resolve_bound(references, &surfaces, search, &self.scope),
      package,
      rest: rest.map(Arc::new),
      surfaces,
      refusal: None,
    }
  }

  /// Reads the bounding box of `name`: the one an `.ogf` declares in its header, or that of what is drawn
  /// for a glTF model.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be found, or an `.ogf` that cannot be read.
  pub fn read_bounds(&self, name: &str) -> XrfResult<Aabb> {
    self
      .find_asset(name)
      .and_then(|asset| {
        if !Self::is_gltf(&asset) {
          return self
            .search
            .read_parsed(&asset, OgfHeaderChunk::read_from_bytes)
            .map(|header| header.bounding_box);
        }

        // Reading the visual reports why a model is refused.
        Ok(
          self
            .read_gltf(&asset)
            .and_then(AuthoredModel::read)
            .map_or_else(|_| PlaceholderVisual::get_bounds(), |it| it.bounds),
        )
      })
      .map_err(|error| Self::refuse(name, &error))
  }

  /// Reads an `.ogf` through the search's shared cache.
  fn read_file(&self, asset: &XrayAsset) -> XrfResult<Arc<OgfFile>> {
    self.search.read_parsed(asset, OgfFile::read_from_bytes)
  }

  /// Reads a glTF file, whose arrays may be in one beside it.
  fn read_gltf(&self, asset: &XrayAsset) -> XrfResult<GltfFile> {
    GltfFile::read(&self.search.read_asset(asset)?, |path| {
      let directory: XrayLogicalPath = asset
        .get_logical_path()
        .parent()
        .ok_or_else(|| XrfError::invalid("the file is in no directory"))?;

      self.search.read(directory.join(path)?.as_str())
    })
  }

  /// Returns whether a visual's file is an authored glTF one.
  fn is_gltf(asset: &XrayAsset) -> bool {
    GltfFormat::find_by_path(Path::new(asset.get_logical_path().as_str())).is_some()
  }

  fn refuse(name: &str, error: &impl Display) -> XrfError {
    XrfError::invalid(format!("Failed to read visual '{name}': {error}"))
  }

  /// Finds a visual as `CModelPool::Instance_Load` does: in the level directory, then in the shared meshes. A name that
  /// is no valid level path is searched only in the shared meshes. In each place the highest-priority root with a file
  /// of that name answers, with an authored glTF one before X-Ray's.
  fn find_asset(&self, name: &str) -> XrfResult<XrayAsset> {
    let rules: XrayAssetRules = XrayAssetType::Ogf
      .get_rules()
      .ok_or_else(|| XrfError::invalid("visuals have no directory of their own"))?;
    let beside: Option<XrayAsset> = self
      .level
      .as_ref()
      .and_then(|level| level.join(&rules.to_logical_path(name)).ok())
      .and_then(|ogf| self.find_model(ogf));

    match beside.or_else(|| self.find_model(rules.locate(name).ok()?)) {
      Some(asset) => Ok(asset),
      None => self
        .search
        .resolve(XrayAssetType::Ogf, name)?
        .into_asset()
        .ok_or_else(|| XrfError::invalid(format!("'{name}' resolves to no model in the mounted roots"))),
    }
  }

  /// Finds the file at `ogf`, or an authored one that stands for it.
  fn find_model(&self, ogf: XrayLogicalPath) -> Option<XrayAsset> {
    let (stem, _) = ogf.as_str().rsplit_once('.')?;
    let mut paths: Vec<XrayLogicalPath> = GltfFormat::ALL
      .into_iter()
      .filter_map(|format| XrayLogicalPath::new(&format!("{stem}.{}", format.get_extension())).ok())
      .collect();

    paths.push(ogf);

    self.search.find_first(&paths)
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

        VisualSkeleton::get_rest_pose(&description.bones)
      }),
      Err(error) => {
        LevelReport::bind_rest_pose(name, &error);

        VisualSkeleton::get_rest_pose(&description.bones)
      }
    }
  }
}
