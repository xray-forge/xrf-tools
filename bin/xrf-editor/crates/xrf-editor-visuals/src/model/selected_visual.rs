use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetSource, AssetTextureDescriptor};
use xrf_material::{XrayMaterialDescriptor, XrayMaterialResolver, XraySurfaceResolver, XrayTextureScope};
use xrf_math::Sphere;
use xrf_ogf::OgfFile;
use xrf_vfs::{XrayRoots, XraySearch};
use xrf_visual::{
  VisualDependencies, VisualExtent, VisualMotions, VisualPackage, VisualPacker, VisualRestPose, VisualSurfaces,
};

use crate::model::{SelectedObject, SelectedObjectDescription, SelectedVisualDescription};
use crate::pose::PosedVisualMotion;

/// One opened model: the visual packed for the renderer, what posing needs of it, and its description, made once at
/// the open and shared by every answer.
pub struct SelectedVisual {
  pub description: Arc<SelectedVisualDescription>,
  pub package: VisualPackage,
  /// What posing needs from the file, or `None` when the visual carries no bind pose.
  pub motions: Option<VisualMotions>,
}

impl SelectedVisual {
  /// Reads the visual `source` names, through a fresh search of `roots` centred on it where it is a file, and resolves
  /// every reference it declares; an SDK `.object` is compiled first.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be searched or the visual cannot be read.
  pub fn read(assets: &AssetMountState, source: AssetSource, roots: XrayRoots) -> TauriResult<Self> {
    let roots: XrayRoots = roots.centred_on(source.physical_path());
    let search: XraySearch = assets.search_fresh(&roots)?;
    // One parse feeds the package and the posing skeleton, sparing a second read of a file that may sit in a volume.
    let (package, motions, object): (VisualPackage, Option<VisualMotions>, Option<SelectedObjectDescription>) =
      if SelectedObject::is_object(&source) {
        let (visual, object) = SelectedObject::read(&source, &search)?;

        (visual.package, visual.motions, Some(object))
      } else {
        let file: Arc<OgfFile> = Self::read_file(&source, &search)?;

        (VisualPacker::pack(&file), VisualMotions::of(&file), None)
      };
    let dependencies: VisualDependencies = VisualDependencies::resolve(&package.description, &search);
    let description: SelectedVisualDescription = SelectedVisualDescription {
      textures: Self::describe_textures(&search, &dependencies),
      materials: Self::describe_materials(&search, &dependencies),
      surfaces: VisualSurfaces::describe(
        &XraySurfaceResolver::open(&search, XrayTextureScope::shared()),
        &package.description,
      ),
      textures_ltx: XrayMaterialResolver::find_textures_ltx(&search),
      object,
      description: package.description.clone(),
      dependencies,
      source,
      roots,
    };

    Ok(Self {
      description: Arc::new(description),
      motions,
      package,
    })
  }

  /// What the page shows of the model.
  pub fn describe(&self) -> Arc<SelectedVisualDescription> {
    Arc::clone(&self.description)
  }

  /// The sphere the model is drawn within, in renderer space, standing in the `(motion, frame)` posed or as bound
  /// without one, less what hangs from `hidden_bones`; none where nothing of it is drawn.
  pub fn measure(&self, posed: Option<(&PosedVisualMotion, u32)>, hidden_bones: &[u32]) -> Option<Sphere> {
    let pose: Option<VisualRestPose> = posed.and_then(|(motion, frame)| {
      let names: Vec<String> = self
        .package
        .description
        .bones
        .iter()
        .map(|bone| bone.name.clone())
        .collect();

      motion.stand_at(names, frame)
    });

    VisualExtent::measure(&self.package, pose.as_ref(), hidden_bones)
  }

  /// Reads a visual, whichever way its source names it: a file from disk, an asset served as it was parsed where the
  /// search's snapshot retains models.
  fn read_file(source: &AssetSource, search: &XraySearch) -> TauriResult<Arc<OgfFile>> {
    match source {
      AssetSource::File { path } => OgfFile::read_from_path(path)
        .map(Arc::new)
        .map_err(|error| format!("Failed to read visual '{path}': {error}")),
      AssetSource::Asset { logical_path } => {
        let Some(asset) = search
          .find(logical_path)
          .map_err(|error| format!("Rejected visual '{logical_path}': {error}"))?
        else {
          return Err(format!(
            "Failed to read visual '{logical_path}': it resolves to nothing"
          ));
        };

        search
          .read_parsed(&asset, OgfFile::read_from_bytes)
          .map_err(|error| format!("Failed to read visual '{logical_path}': {error}"))
      }
    }
  }

  /// Describes the file behind every located texture reference, once per file.
  fn describe_textures(
    search: &XraySearch,
    dependencies: &VisualDependencies,
  ) -> HashMap<String, AssetTextureDescriptor> {
    let mut described: HashMap<String, AssetTextureDescriptor> = HashMap::new();

    for texture in &dependencies.textures {
      for asset in texture.resolution.get_assets() {
        let path: &str = asset.get_logical_path().as_str();

        if described.contains_key(path) {
          continue;
        }

        if let Some(descriptor) = AssetTextureDescriptor::describe(search, asset) {
          described.insert(String::from(path), descriptor);
        }
      }
    }

    described
  }

  /// Describes the material the renderer builds for every declared texture reference, once per reference.
  fn describe_materials(
    search: &XraySearch,
    dependencies: &VisualDependencies,
  ) -> HashMap<String, XrayMaterialDescriptor> {
    let mut described: HashMap<String, XrayMaterialDescriptor> = HashMap::new();

    for texture in &dependencies.textures {
      if described.contains_key(&texture.reference) {
        continue;
      }

      described.insert(
        texture.reference.clone(),
        XrayMaterialResolver::describe_texture(search, &XrayTextureScope::shared(), &texture.reference),
      );
    }

    described
  }
}
