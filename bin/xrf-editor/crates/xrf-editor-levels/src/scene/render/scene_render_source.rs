use std::sync::{Arc, OnceLock};

use xray_editable_object::EditableObjectFile;
use xrf_collections::HashMap;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_level_presentation::convert_texture_reference;
use xrf_level_source::SpawnVisual;
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_material_xray_import::XraySurfaceResolver;
use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelDetails, RenderLevelHelpers, RenderLevelParticles, RenderLevelSource, RenderLevelSpawn,
  RenderLoadFailure, RenderSpawnCategory, RenderSpawnModel, RenderSpawnModels, RenderSpawnObject,
  StaticObjectHemisphere,
};
use xrf_renderer_host::TextureResolver;
use xrf_vfs::XraySearch;
use xrf_visual::{LightDescription, SectorPackage, VisualPoser};
use xrf_world::{WorldLevelSource, WorldLevelWeather};

use crate::render::ShownSource;
use crate::report::SceneReport;
use crate::scene::{
  SceneDrawnObject, SceneDrawnObjects, SceneDrawnObjectsPart, SceneHelpersPart, SceneObjectCompiler, SceneObjectModels,
  SceneOccluderLook, SceneRenderId, SceneSpawnModels, SceneSpawnModelsPart, SceneSpawnVisualsPart, SceneSurfaceKind,
  SceneSurfaceKinds, SelectedScene,
};

/// Open scene as the native renderer draws it, without sectors or a level.
///
/// - A scene object is a model compiled from its `.object`: an occluder in its fill colour ([`SceneOccluderLook`]), and
///   the surfaces a player never sees as separate models the page can switch ([`SceneSurfaceKind`]).
/// - A spawn point whose packet names a visual of the game data is that model in its rest pose.
/// - An object without geometry is drawn as its helper.
///
/// Models are textured from the game data and lit by the open sky. Everything is named by its object's
/// [`SceneRenderId`].
pub struct SceneRenderSource {
  scene: Arc<SessionSnapshot<SelectedScene>>,
  assets: AssetMountState,
  /// Textures resolved on demand in the scene's game data and the shared scope, kept by the session's later sources.
  /// Without game data, the renderer draws its placeholder.
  textures: Arc<TextureResolver>,
  /// Classifier of surfaces by the game data's compiler shaders, read with the first model.
  kinds: OnceLock<SceneSurfaceKinds>,
}

impl SceneRenderSource {
  /// Renderer group of every spawn point's model, regardless of the entity's class. Nothing else in a scene uses the
  /// items group, so the page switches these models by it.
  const SPAWN_CATEGORY: RenderSpawnCategory = RenderSpawnCategory::Items;

  /// Creates a source drawing `scene`.
  pub fn new(scene: Arc<SessionSnapshot<SelectedScene>>, assets: AssetMountState) -> Self {
    let textures: TextureResolver = TextureResolver::new(scene.game.roots.clone(), XrayTextureScope::shared(), []);

    Self {
      scene,
      assets,
      textures: Arc::new(textures),
      kinds: OnceLock::new(),
    }
  }

  /// Returns the scene key shared by every source of a session, regardless of its snapshot.
  pub fn format_scene_key(session_id: SessionId) -> String {
    format!("scene {session_id}")
  }

  /// Returns the snapshot this source draws.
  pub fn get_scene(&self) -> &Arc<SessionSnapshot<SelectedScene>> {
    &self.scene
  }

  /// Returns whether this source shares the texture resolver of `other`, as a following source does.
  #[cfg(test)]
  pub fn shares_textures_with(&self, other: &Self) -> bool {
    Arc::ptr_eq(&self.textures, &other.textures)
  }

  /// Returns the drawn scene objects, shared with the page's description.
  ///
  /// # Errors
  ///
  /// Returns an error when the scene's objects roots cannot be searched.
  fn get_drawn(&self) -> XrfResult<Arc<SceneDrawnObjects>> {
    Ok(SceneDrawnObjectsPart::get(&self.scene, &self.search_objects()?))
  }

  /// Returns a search of the scene's objects roots, for library objects.
  fn search_objects(&self) -> XrfResult<XraySearch> {
    self.assets.search(&self.scene.objects_roots).map_err(XrfError::invalid)
  }

  /// Returns a search of the scene's game data, for textures, shaders and the spawn points' visuals.
  fn search_game(&self) -> XrfResult<XraySearch> {
    self.assets.search(&self.scene.game.roots).map_err(XrfError::invalid)
  }

  /// Returns the spawn points drawn as models, found on first use.
  ///
  /// # Errors
  ///
  /// Returns an error when the scene's game data cannot be searched.
  fn get_spawn_models(&self) -> XrfResult<Arc<SceneSpawnModels>> {
    Ok(SceneSpawnModelsPart::get(&self.scene, &self.search_game()?))
  }

  /// Builds the model of a spawn point's `visual` in its rest pose and registers its textures with the resolver.
  fn pose_visual(&self, name: &str, visual: &SpawnVisual) -> RenderSpawnModel {
    self
      .textures
      .extend(visual.textures.iter().map(convert_texture_reference));

    RenderSpawnModel {
      name: name.to_owned(),
      package: VisualPoser::pose(&visual.package, visual.rest.as_deref()),
      surfaces: visual.surfaces.clone(),
      skeleton: None,
    }
  }

  /// Returns the classifier of surfaces by the compiler shaders in `game`, read once.
  fn get_kinds(&self, game: &XraySearch) -> &SceneSurfaceKinds {
    self.kinds.get_or_init(|| SceneSurfaceKinds::open(game))
  }

  /// Lists the surface kinds of `object` whose models are among `names`.
  fn list_asked(object: &SceneDrawnObject, names: &[String]) -> Vec<SceneSurfaceKind> {
    SceneSurfaceKind::ALL
      .into_iter()
      .filter(|kind| names.contains(&kind.format_model_name(&object.reference)))
      .collect()
  }
}

impl ShownSource for SceneRenderSource {
  type Value = SelectedScene;

  fn get_snapshot(&self) -> &Arc<SessionSnapshot<SelectedScene>> {
    &self.scene
  }

  /// Keeps the resolved textures; the compiler shaders are read again with the first model.
  fn follow(&self, next: Arc<SessionSnapshot<SelectedScene>>) -> Self {
    Self {
      scene: next,
      assets: AssetMountState::clone(&self.assets),
      textures: Arc::clone(&self.textures),
      kinds: OnceLock::new(),
    }
  }
}

impl RenderAssetSource for SceneRenderSource {
  fn get_texture_scope(&self, reference: &str) -> &str {
    self.textures.get_texture_scope(self.assets.get_host(), reference)
  }

  /// Generates an occluder's fill, and reads any other texture from the scene's game data.
  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    match SceneOccluderLook::read_texture(reference)? {
      Some(fill) => Ok(Some(fill)),
      None => self.textures.read(self.assets.get_host(), reference),
    }
  }

  fn read_texture_sequence(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read_sequence(self.assets.get_host(), reference)
  }

  fn is_texture_sequence(&self, reference: &str) -> bool {
    self.textures.is_sequence(self.assets.get_host(), reference)
  }

  fn forget_textures(&self, names: &[String]) {
    self.textures.forget(names);
  }

  fn get_texture_stamp(&self, reference: &str) -> Option<u64> {
    self.textures.get_stamp(self.assets.get_host(), reference)
  }
}

impl RenderLevelSource for SceneRenderSource {
  fn get_sector_count(&self) -> u32 {
    0
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &[]
  }
}

impl WorldLevelSource for SceneRenderSource {
  /// Returns the session's key, so every viewport showing the session shares one scene.
  fn get_scene_key(&self) -> Option<String> {
    Some(Self::format_scene_key(self.scene.session_id))
  }

  fn pack_sector(&self, sector: u32) -> XrfResult<SectorPackage> {
    Err(XrfError::not_found(format!("A scene has no sector {sector}")))
  }

  fn read_lights(&self) -> XrfResult<Vec<LightDescription>> {
    Ok(Vec::new())
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    Ok(WorldLevelWeather::default())
  }

  fn read_weather_cycle(&self, name: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Err(XrfError::not_found(format!("A scene plays no weather '{name}'")))
  }

  /// Lists every scene object, with a model per surface kind ([`SceneSurfaceKind`]), and then every spawn model, each
  /// named by its [`SceneRenderId`].
  ///
  /// Visuals are in first-placed order: a scene object's by its library object reference, followed by its other kinds,
  /// and a spawn model's by its file. The kinds an object has are known only once it is read, so a kind it lacks loads
  /// no model.
  fn read_spawn(&self) -> XrfResult<RenderLevelSpawn> {
    let drawn: Arc<SceneDrawnObjects> = self.get_drawn()?;
    let models: Arc<SceneSpawnModels> = self.get_spawn_models()?;
    let mut visuals: Vec<String> = Vec::new();
    let mut indices: HashMap<String, u32> = HashMap::new();
    let mut stand = |name: String| -> u32 {
      *indices.entry(name).or_insert_with_key(|name| {
        visuals.push(name.clone());

        (visuals.len() - 1) as u32
      })
    };
    let mut objects: Vec<RenderSpawnObject> =
      Vec::with_capacity(drawn.objects.len() * SceneSurfaceKind::ALL.len() + models.objects.len());

    for object in &drawn.objects {
      if let Some(id) = SceneRenderId::of(&object.id) {
        // The visuals of one object are adjacent, so one batch of the renderer's reads usually covers them all.
        for kind in SceneSurfaceKind::ALL {
          objects.push(RenderSpawnObject {
            index: id.get_part(kind).0,
            group: kind.get_category().into(),
            visual: stand(kind.format_model_name(&object.reference)),
            transform: object.get_render_transform(),
          });
        }
      }
    }

    for model in &models.objects {
      if let Some(id) = SceneRenderId::of(&model.id) {
        objects.push(RenderSpawnObject {
          index: id.0,
          group: Self::SPAWN_CATEGORY.into(),
          visual: stand(model.get_model_name()),
          transform: model.get_render_transform(),
        });
      }
    }

    Ok(RenderLevelSpawn {
      visuals,
      objects,
      detail: 0.0,
    })
  }

  /// Reads each named model: library objects once per batch, compiled per surface kind, and spawn visuals in `pose`, or
  /// their rest pose without one. An object that fails is skipped and reported once.
  fn read_spawn_models(&self, names: &[String], pose: Option<&str>) -> XrfResult<RenderSpawnModels> {
    let drawn: Arc<SceneDrawnObjects> = self.get_drawn()?;
    let objects: XraySearch = self.search_objects()?;
    let game: XraySearch = self.search_game()?;
    let spawn_models: Arc<SceneSpawnModels> = SceneSpawnModelsPart::get(&self.scene, &game);
    let surfaces: XraySurfaceResolver = XraySurfaceResolver::open(&game, XrayTextureScope::shared());
    let compiler: SceneObjectCompiler<'_> = SceneObjectCompiler {
      surfaces: &surfaces,
      kinds: self.get_kinds(&game),
    };
    let read_models = |object: &SceneDrawnObject| -> TauriResult<SceneObjectModels> {
      objects
        .read(&object.logical_path)
        .and_then(EditableObjectFile::read_from_bytes)
        .map_err(|error| format!("Library object '{}' does not read: {error}", object.logical_path))
        .and_then(|file| compiler.compile(object, file, &Self::list_asked(object, names)))
        .inspect_err(|reason| SceneReport::undrawn_object(&object.reference, reason))
    };
    // Models of each library object by its reference, compiled for the first of its visuals in this batch.
    let mut compiled: HashMap<String, TauriResult<SceneObjectModels>> = HashMap::new();
    let mut models: Vec<RenderSpawnModel> = Vec::with_capacity(names.len());
    let mut failures: Vec<RenderLoadFailure> = Vec::new();

    SceneSpawnVisualsPart::with_reader(&self.scene, &game, |reader| {
      for name in names {
        let kind: SceneSurfaceKind = SceneSurfaceKind::of_model(name);
        let read: TauriResult<Option<RenderSpawnModel>> = match drawn.find(kind.get_reference(name)) {
          Some(object) => match compiled
            .entry(object.reference.clone())
            .or_insert_with(|| read_models(object))
          {
            Ok(models) => Ok(models.take(kind)),
            // A compile failure is reported once, by the object's main model.
            Err(reason) if kind == SceneSurfaceKind::Drawn => Err(reason.clone()),
            Err(_) => Ok(None),
          },
          None => match spawn_models.find_model(name) {
            // The reader logs a visual that does not read.
            Some(model) => pose
              .map_or_else(
                || reader.get(&model.visual),
                |pose| reader.get_posed(&model.visual, pose),
              )
              .map(|visual| {
                // A refused model is among the failures too, though a placeholder is drawn for it.
                failures.extend(visual.refusal.as_ref().map(|error| RenderLoadFailure {
                  name: name.clone(),
                  reason: error.to_string(),
                }));

                Some(self.pose_visual(name, &visual))
              })
              .map_err(|error| error.to_string()),
            None => Err(format!("No scene object or spawn point stands as model '{name}'"))
              .inspect_err(|reason| SceneReport::undrawn_object(name, reason)),
          },
        };

        match read {
          Ok(model) => models.extend(model),
          Err(reason) => failures.push(RenderLoadFailure {
            name: name.clone(),
            reason,
          }),
        }
      }
    });

    Ok(RenderSpawnModels { models, failures })
  }

  /// Returns the helpers of the objects without geometry; a spawn point drawn as a model keeps only its volume.
  fn read_helpers(&self) -> XrfResult<RenderLevelHelpers> {
    Ok(SceneHelpersPart::get(&self.scene, &self.search_game()?).helpers.clone())
  }

  /// Returns an open sky on every side, since no level shades the objects.
  fn get_fallback_hemisphere(&self) -> Option<StaticObjectHemisphere> {
    Some(StaticObjectHemisphere::OPEN)
  }

  fn read_details(&self) -> XrfResult<Option<RenderLevelDetails>> {
    Ok(None)
  }

  fn read_particles(&self) -> XrfResult<Option<RenderLevelParticles>> {
    Ok(None)
  }
}
