use std::fmt::Display;
use std::sync::{Arc, OnceLock};

use xray_ogf::{OgfFile, OgfHeaderChunk, OgfSkeleton};
use xrf_collections::BTreeSet;
use xrf_definition::DefinitionIssues;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfFormat;
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_material_xray_import::XraySurfaceResolver;
use xrf_math::Aabb;
use xrf_model_definition::{ModelDefinitions, ModelName, ModelSource};
use xrf_model_gltf_import::ModelImageReference;
use xrf_vfs::{XrayAsset, XrayAssetRules, XrayAssetType, XrayLogicalPath, XraySearch};
use xrf_visual::{
  AnimatedSkeleton, VisualDependencies, VisualDescription, VisualMotions, VisualPackage, VisualPacker, VisualRestPose,
  VisualSkeleton,
};

use crate::parts::LevelTextureReference;
use crate::report::LevelReport;
use crate::visuals::authored_clips::AuthoredClips;
use crate::visuals::authored_file::AuthoredFile;
use crate::visuals::authored_model::AuthoredModel;
use crate::visuals::placeholder_visual::PlaceholderVisual;
use crate::visuals::spawn_visual_key::SpawnVisualKey;
use crate::visuals::visual_file::VisualFile;
use crate::visuals::{BindPoseVisual, SpawnVisual, SpawnVisuals};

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

  /// Creates a reader into `visuals` that resolves textures in `scope` and searches only shared models until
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
  #[must_use]
  pub fn beside(self, level: Option<XrayLogicalPath>) -> Self {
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

    if let Some(read) = self.visuals.find(&key) {
      return read;
    }

    let file: XrfResult<VisualFile> = self.find_file(name);

    // A visual is read on one thread, so what can be read on every worker is read before.
    if let Ok(VisualFile::Authored(file)) = &file {
      self.open_clips(self.get_definitions()).read_ahead(file);
    }

    self.visuals.get_or_read(key, || {
      self
        .read(name, motion, file)
        .map(Arc::new)
        .inspect_err(|error| LevelReport::undrawn_visual(name, error))
    })
  }

  /// Reads `name` in its bind pose, for a picture of it alone. No clip is read, and nothing is kept.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be found or read. A glTF model that is refused is one too: no placeholder
  /// stands for it.
  pub fn read_bind_pose(&self, name: &str) -> XrfResult<BindPoseVisual> {
    match self.find_file(name)? {
      VisualFile::Xray(asset) => self.read_xray_bind_pose(&asset),
      VisualFile::Authored(file) => self.read_authored_bind_pose(&file, self.get_definitions()),
    }
    .map_err(|error| Self::refuse(name, &error))
  }

  /// Reads the bounding box of what [`Self::read_bind_pose`] reads: the one an `.ogf` declares in its header, or that of
  /// a glTF model.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_bind_pose`] does.
  pub fn read_bind_pose_bounds(&self, name: &str) -> XrfResult<Aabb> {
    match self.find_file(name)? {
      VisualFile::Xray(asset) => self.read_declared_bounds(&asset),
      VisualFile::Authored(file) => {
        AuthoredModel::read_bind_pose(&file, &self.open_clips(self.get_definitions())).map(|it| it.bounds)
      }
    }
    .map_err(|error| Self::refuse(name, &error))
  }

  /// Reads the glTF file at `path` in its bind pose, as [`Self::read_bind_pose`] reads a visual, whatever a definition
  /// tells of it. No definition is read.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is not there, does not read or is refused.
  pub fn read_gltf_bind_pose(&self, path: &XrayLogicalPath) -> XrfResult<BindPoseVisual> {
    self
      .read_authored_bind_pose(
        &AuthoredFile {
          path: String::from(path.as_str()),
          ..AuthoredFile::default()
        },
        &ModelDefinitions::default(),
      )
      .map_err(|error| Self::refuse(path.as_str(), &error))
  }

  /// Returns the skeleton `name` plays motions on: those of the animation files an `.ogf` names, parsed once through the
  /// search's cache, or the clips in a glTF model's own file and of the clip sets that its definition names.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be read or has no bind pose.
  pub fn read_skeleton(&self, name: &str) -> XrfResult<AnimatedSkeleton> {
    let asset: XrayAsset = match self.find_file(name).map_err(|error| Self::refuse(name, &error))? {
      VisualFile::Xray(asset) => asset,
      VisualFile::Authored(file) => {
        let skeleton: AnimatedSkeleton = AuthoredModel::read_skeleton(&file, &self.open_clips(self.get_definitions()))
          .map_err(|error| Self::refuse(name, &error))?;

        if skeleton.count_bones() == 0 {
          return Err(Self::refuse(name, &"it carries no bones to animate"));
        }

        return Ok(skeleton);
      }
    };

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

  /// Returns whether [`Self::get`] would find a file or a definition for `name`, without reading the file.
  pub fn is_found(&self, name: &str) -> bool {
    self.find_file(name).is_ok()
  }

  /// Returns the glTF file that the definition of `name` names when it is not there, so that a placeholder is drawn;
  /// `None` for a visual whose file is there, or that is not found at all.
  pub fn find_missing_source(&self, name: &str) -> Option<String> {
    let VisualFile::Authored(AuthoredFile { path, .. }) = self.find_file(name).ok()? else {
      return None;
    };
    let is_there: bool = self.search.find(&path).is_ok_and(|asset| asset.is_some());

    (!is_there).then_some(path)
  }

  /// Returns the path of our shared model `name` when X-Ray's file in a root of higher priority is drawn in its place;
  /// `None` when ours is drawn or there is none.
  pub fn find_hidden_model(&self, name: &str) -> Option<String> {
    let rules: XrayAssetRules = XrayAssetType::Ogf.get_rules()?;
    let VisualFile::Xray(drawn) = self.find_file(name).ok()? else {
      return None;
    };

    // A level's own file is meant to be drawn before a shared one.
    if *drawn.get_logical_path() != rules.locate(name).ok()? {
      return None;
    }

    let authored: XrayLogicalPath = Self::locate_authored(rules, name)?;
    let hidden: XrayAsset = self
      .search
      .find_first(&Self::list_authored(&authored, self.find_source(&authored)))?;

    Some(String::from(hidden.get_logical_path().as_str()))
  }

  /// Returns whether `name`'s file holds geometry [`Self::get`] can pack, without packing it. Static vertices alone of an
  /// `.ogf` pack to nothing. A glTF model is always drawn, as a placeholder when it is refused.
  pub fn is_drawable(&self, name: &str) -> bool {
    self.find_file(name).is_ok_and(|file| match file {
      VisualFile::Xray(asset) => self
        .read_file(&asset)
        .is_ok_and(|file| VisualPacker::holds_skinned_vertices(&file)),
      VisualFile::Authored(_) => true,
    })
  }

  /// Reads and packs the visual `name` from `file`, or returns the error of finding it.
  fn read(&self, name: &str, motion: &str, file: XrfResult<VisualFile>) -> XrfResult<SpawnVisual> {
    let asset: XrayAsset = match file.map_err(|error| Self::refuse(name, &error))? {
      VisualFile::Xray(asset) => asset,
      VisualFile::Authored(file) => {
        return Ok(self.read_authored(name, &file, motion).unwrap_or_else(|error| {
          LevelReport::refused_visual(name, &error);

          SpawnVisual {
            refusal: Some(Self::refuse(name, &error)),
            ..self.dress(PlaceholderVisual::pack(), None, &[])
          }
        }));
      }
    };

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

    Ok(self.dress(package, rest, &[]))
  }

  fn read_xray_bind_pose(&self, asset: &XrayAsset) -> XrfResult<BindPoseVisual> {
    let file: Arc<OgfFile> = self.read_file(asset)?;
    let mut package: VisualPackage = VisualPacker::pack(&file);

    Ok(BindPoseVisual {
      surfaces: self.dress_submeshes(&mut package, &[]),
      package,
      skeleton: VisualMotions::of(&file)
        .map(|motions| motions.create_bind_skeleton())
        .transpose()?
        .map(Arc::new),
    })
  }

  fn read_authored_bind_pose(&self, file: &AuthoredFile, definitions: &ModelDefinitions) -> XrfResult<BindPoseVisual> {
    let AuthoredModel {
      mut package,
      images,
      skeleton,
      ..
    } = AuthoredModel::read_bind_pose(file, &self.open_clips(definitions))?;

    Ok(BindPoseVisual {
      surfaces: self.dress_submeshes(&mut package, &images),
      package,
      skeleton: (skeleton.count_bones() > 0).then(|| Arc::new(skeleton)),
    })
  }

  /// Reads an authored model, posed by the first frame of `motion`.
  fn read_authored(&self, name: &str, file: &AuthoredFile, motion: &str) -> XrfResult<SpawnVisual> {
    let AuthoredModel {
      package,
      images,
      skeleton,
      unused_materials,
      ..
    } = AuthoredModel::read(file, &self.open_clips(self.get_definitions()))?;

    for material in &unused_materials {
      LevelReport::unused_material_remap(name, material);
    }

    let rest: Option<VisualRestPose> = skeleton.pose_start(motion).or_else(|| {
      VisualSkeleton::get_rest_pose(&package.description.bones)
        .inspect(|_| LevelReport::empty_rest_motion(name, motion))
    });

    Ok(self.dress(package, rest, &images))
  }

  /// Finds the surfaces and textures of a packed visual, with those of `images` that its submeshes have.
  fn dress(
    &self,
    mut package: VisualPackage,
    rest: Option<VisualRestPose>,
    images: &[Option<ModelImageReference>],
  ) -> SpawnVisual {
    let surfaces: Vec<XraySurfaceDescriptor> = self.dress_submeshes(&mut package, images);
    let references: BTreeSet<String> = package
      .description
      .submeshes
      .iter()
      .filter_map(|submesh| submesh.texture_name.clone())
      .filter(|reference| !reference.is_empty())
      .collect();

    SpawnVisual {
      // Resolved as level surfaces are, so a model shades with its base's bump pair and detail.
      textures: LevelTextureReference::resolve_bound(references, &surfaces, &self.search, &self.scope),
      package,
      rest: rest.map(Arc::new),
      surfaces,
      refusal: None,
    }
  }

  /// Finds the surface of each submesh. One that has one of `images` is coloured by it, and shades as its material tells.
  fn dress_submeshes(
    &self,
    package: &mut VisualPackage,
    images: &[Option<ModelImageReference>],
  ) -> Vec<XraySurfaceDescriptor> {
    let resolver: &XraySurfaceResolver = self
      .resolver
      .get_or_init(|| XraySurfaceResolver::open(&self.search, self.scope.clone()));
    let submeshes = &mut package.description.submeshes;
    let surfaces: Vec<XraySurfaceDescriptor> = submeshes
      .iter()
      .map(|submesh| resolver.describe_submesh(submesh.shader_name.as_deref(), submesh.texture_name.as_deref()))
      .collect();

    for (submesh, image) in submeshes.iter_mut().zip(images) {
      if let Some(image) = image {
        submesh.texture_name = Some(image.to_string());
      }
    }

    surfaces
  }

  /// Reads the bounding box of `name`: the one an `.ogf` declares in its header, or that of what is drawn
  /// for a glTF model.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be found, or an `.ogf` that cannot be read.
  pub fn read_bounds(&self, name: &str) -> XrfResult<Aabb> {
    self
      .find_file(name)
      .and_then(|file| match file {
        VisualFile::Xray(asset) => self.read_declared_bounds(&asset),
        // Reading the visual reports why a model is refused.
        VisualFile::Authored(file) => Ok(
          AuthoredModel::read(&file, &self.open_clips(self.get_definitions()))
            .map_or_else(|_| PlaceholderVisual::get_bounds(), |it| it.bounds),
        ),
      })
      .map_err(|error| Self::refuse(name, &error))
  }

  /// Reads the bounding box that an `.ogf` declares in its header.
  fn read_declared_bounds(&self, asset: &XrayAsset) -> XrfResult<Aabb> {
    self
      .search
      .read_parsed(asset, OgfHeaderChunk::read_from_bytes)
      .map(|header| header.bounding_box)
  }

  /// Reads an `.ogf` through the search's shared cache.
  fn read_file(&self, asset: &XrayAsset) -> XrfResult<Arc<OgfFile>> {
    self.search.read_parsed(asset, OgfFile::read_from_bytes)
  }

  fn refuse(name: &str, error: &impl Display) -> XrfError {
    XrfError::invalid(format!("Failed to read visual '{name}': {error}"))
  }

  /// Finds a visual as `CModelPool::Instance_Load` does: in the level directory, then among the shared models. A name
  /// that is no valid level path is searched only among the shared ones.
  fn find_file(&self, name: &str) -> XrfResult<VisualFile> {
    let rules: XrayAssetRules = XrayAssetType::Ogf
      .get_rules()
      .ok_or_else(|| XrfError::invalid("visuals have no directory of their own"))?;
    let beside: Option<VisualFile> = self
      .level
      .as_ref()
      .and_then(|level| level.join(&rules.to_logical_path(name)).ok())
      .and_then(|ogf| self.find_model(&ogf, &ogf, None));

    match beside.or_else(|| self.find_shared_model(rules, name)) {
      Some(file) => Ok(file),
      None => self
        .search
        .resolve(XrayAssetType::Ogf, name)?
        .into_asset()
        .map(VisualFile::Xray)
        .ok_or_else(|| XrfError::invalid(format!("'{name}' resolves to no model in the mounted roots"))),
    }
  }

  /// Finds the shared model that X-Ray calls `reference`: ours under [`ModelName::DIRECTORY`], by its definition too,
  /// or the file of X-Ray in its own directory.
  fn find_shared_model(&self, rules: XrayAssetRules, reference: &str) -> Option<VisualFile> {
    let authored: XrayLogicalPath = Self::locate_authored(rules, reference)?;

    self.find_model(&authored, &rules.locate(reference).ok()?, self.find_source(&authored))
  }

  /// Returns the place of our shared model that X-Ray calls `reference`, with X-Ray's extension.
  fn locate_authored(rules: XrayAssetRules, reference: &str) -> Option<XrayLogicalPath> {
    XrayLogicalPath::new(ModelName::DIRECTORY)
      .and_then(|it| it.join(&rules.to_logical_path(reference)))
      .ok()
  }

  /// Finds what the definition of the shared model at `authored` tells, if it has one.
  fn find_source(&self, authored: &XrayLogicalPath) -> Option<&ModelSource> {
    let name: String = ModelName::of_place(authored.as_str().rsplit_once('.')?.0);

    self.get_definitions().get(&name)
  }

  fn get_definitions(&self) -> &ModelDefinitions {
    self.visuals.get_or_read_definitions(|| self.read_definitions())
  }

  /// Returns the clips that the authored models of this reader play by `definitions`.
  fn open_clips<'a>(&'a self, definitions: &'a ModelDefinitions) -> AuthoredClips<'a> {
    AuthoredClips {
      search: &self.search,
      definitions,
      visuals: &self.visuals,
    }
  }

  /// Lists the files that may give the model at `authored`, but for the extension: the definition `source` is from
  /// first, then a glTF file of each format.
  fn list_authored(authored: &XrayLogicalPath, source: Option<&ModelSource>) -> Vec<XrayLogicalPath> {
    let path: &str = authored.as_str();
    let stem: &str = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
    let definition: Option<XrayLogicalPath> = source.and_then(|it| XrayLogicalPath::new(&it.definition).ok());
    let files = GltfFormat::ALL
      .into_iter()
      .filter_map(|format| XrayLogicalPath::new(&format!("{stem}.{}", format.get_extension())).ok());

    definition.into_iter().chain(files).collect()
  }

  /// Finds X-Ray's file at `ogf`, or an authored one that stands for it, at `authored` but for the extension. The
  /// highest-priority root with any of them answers. In one root what `source` tells comes first, X-Ray's file last.
  fn find_model(
    &self,
    authored: &XrayLogicalPath,
    ogf: &XrayLogicalPath,
    source: Option<&ModelSource>,
  ) -> Option<VisualFile> {
    let mut paths: Vec<XrayLogicalPath> = Self::list_authored(authored, source);

    paths.push(ogf.clone());

    let asset: XrayAsset = self.search.find_first(&paths)?;
    let found: &XrayLogicalPath = asset.get_logical_path();

    // A mod may replace the source's file alone, which leaves the definition in force.
    if let Some(source) = source
      && [&*source.definition, source.path.as_str()]
        .into_iter()
        .any(|path| XrayLogicalPath::new(path).is_ok_and(|it| it == *found))
    {
      return Some(VisualFile::Authored(AuthoredFile {
        path: source.path.clone(),
        material_remaps: source.material_remaps.clone(),
        rig: source.rig.clone(),
        clip_sets: source.clip_sets.clone(),
      }));
    }

    Some(if found == ogf {
      VisualFile::Xray(asset)
    } else {
      VisualFile::Authored(AuthoredFile {
        path: String::from(found.as_str()),
        ..AuthoredFile::default()
      })
    })
  }

  /// Reads the definitions of models. A file that does not read is logged, and the rest still count.
  fn read_definitions(&self) -> ModelDefinitions {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let definitions: ModelDefinitions = ModelDefinitions::read_layer(&self.search, &mut issues)
      .map(|layer| ModelDefinitions::read(&[layer], &mut issues))
      .inspect_err(LevelReport::unreadable_model_definitions)
      .unwrap_or_default();

    LevelReport::model_definition_issues(&issues);

    definitions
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
