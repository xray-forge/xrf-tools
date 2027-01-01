use xray_editable_object::{EditableObjectFile, EditableOccluder};
use xray_object_rawdata::{ObjectCompileOptions, ObjectCompileSource};
use xrf_editor_core::TauriResult;
use xrf_material::Material;
use xrf_material_xray_import::{XrayMaterialImport, XraySurfaceResolver};
use xrf_object_visual::ObjectVisual;
use xrf_renderer_contract::RenderSpawnModel;
use xrf_visual::VisualPoser;

use crate::scene::{
  SceneDrawnObject, SceneObjectModels, SceneObjectParts, SceneOccluderLook, SceneSurfaceKind, SceneSurfaceKinds,
};

/// Compiles a scene's library objects to models, with textures and shaders from the scene's game data.
///
/// Each surface kind ([`SceneSurfaceKind`]) is a separate model. An occluder is one model drawn with its fill colour,
/// as the editor draws it.
pub(crate) struct SceneObjectCompiler<'a> {
  /// Resolver of surfaces in the scene's game data.
  pub surfaces: &'a XraySurfaceResolver,
  /// Classifier of surfaces by kind.
  pub kinds: &'a SceneSurfaceKinds,
}

impl SceneObjectCompiler<'_> {
  /// Compiles the models of `kinds` from `file`, the library object that `object` places.
  ///
  /// # Errors
  ///
  /// Returns an error when a part of the library object does not compile.
  pub(crate) fn compile(
    &self,
    object: &SceneDrawnObject,
    file: EditableObjectFile,
    kinds: &[SceneSurfaceKind],
  ) -> TauriResult<SceneObjectModels> {
    let occluder: Option<EditableOccluder> = file.get_occluder();
    let mut parts: SceneObjectParts = match occluder {
      Some(_) => SceneObjectParts::whole(SceneSurfaceKind::Drawn, file),
      None => self.kinds.split(file, kinds),
    };
    let part: ScenePartCompile<'_> = ScenePartCompile {
      object,
      surfaces: self.surfaces,
      occluder,
    };
    let mut models: SceneObjectModels = SceneObjectModels::default();

    for kind in kinds {
      if let Some(model) = part.compile(kind.format_model_name(&object.reference), parts.take(*kind))? {
        models.insert(*kind, model);
      }
    }

    Ok(models)
  }
}

/// Inputs shared by every part of one library object; an `occluder`'s fill replaces the object's surfaces.
struct ScenePartCompile<'a> {
  object: &'a SceneDrawnObject,
  surfaces: &'a XraySurfaceResolver,
  occluder: Option<EditableOccluder>,
}

impl ScenePartCompile<'_> {
  /// Compiles `part` to the model `name` in its stored pose, or returns `None` without a part.
  ///
  /// # Errors
  ///
  /// Returns an error when the part does not compile.
  fn compile(&self, name: String, part: Option<EditableObjectFile>) -> TauriResult<Option<RenderSpawnModel>> {
    let Some(part) = part else {
      return Ok(None);
    };
    let Self {
      object,
      surfaces,
      occluder,
    } = self;
    // The default tangent method matches the CLI's; only a skeleton's compile reads it.
    let mut visual: ObjectVisual = ObjectVisual::compile(
      &part,
      &ObjectCompileSource {
        source_file: object.logical_path.clone(),
        convertor: String::from("xrf-editor levels"),
        built_at: 0,
      },
      &ObjectCompileOptions::default(),
    )
    .map_err(|error| format!("Library object '{}' does not compile: {error}", object.logical_path))?;

    // Dropped before posing copies the package, so the peak memory is the model and its copy.
    drop(part);

    let materials: Vec<Material> = match occluder {
      Some(occluder) => SceneOccluderLook::dress(*occluder, &mut visual.package.description),
      None => visual
        .package
        .description
        .submeshes
        .iter()
        .map(|submesh| {
          let texture: Option<&str> = submesh.texture_name.as_deref();

          XrayMaterialImport::read(
            &surfaces.describe_submesh(submesh.shader_name.as_deref(), texture),
            texture,
          )
        })
        .collect(),
    };

    Ok(Some(RenderSpawnModel {
      name,
      package: VisualPoser::pose(&visual.package, None),
      materials,
      skeleton: None,
    }))
  }
}
