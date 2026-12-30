use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::material::{PbrMetallicRoughness, StrengthFactor};
use xrf_gltf::json::texture::Info;
use xrf_gltf::json::{Image, Index, Material, Texture};
use xrf_gltf::{GltfBuilder, format_uri};
use xrf_vfs::{XrayAsset, XrayAssetType, XrayLogicalPath, XraySearch};
use xrf_visual::VisualSubmesh;

/// Materials of one model by name, and the textures they show.
pub(crate) struct ModelMaterials<'a> {
  search: &'a XraySearch,
  /// Steps from the model's directory up to the root of its tree, as a relative path.
  to_root: String,
  materials: HashMap<String, Index<Material>>,
  /// Texture of the document by its reference, or `None` for one that was not found.
  shown: HashMap<String, Option<Index<Texture>>>,
  pub(crate) textures: Vec<XrayAsset>,
  pub(crate) missing: Vec<String>,
}

impl<'a> ModelMaterials<'a> {
  /// Creates the materials of a model written at `path`.
  pub(crate) fn new(search: &'a XraySearch, path: &XrayLogicalPath) -> Self {
    Self {
      search,
      to_root: "../".repeat(path.as_str().matches('\\').count()),
      materials: HashMap::default(),
      shown: HashMap::default(),
      textures: Vec::new(),
      missing: Vec::new(),
    }
  }

  /// Returns the material of a part, added to the document at its first use.
  ///
  /// # Errors
  ///
  /// Returns an error when the part names no texture or no shader, or its texture cannot be a path.
  pub(crate) fn describe(&mut self, builder: &mut GltfBuilder, submesh: &VisualSubmesh) -> XrfResult<Index<Material>> {
    let texture: Option<&String> = submesh.texture_name.as_ref().filter(|it| !it.is_empty());
    let shader: Option<&String> = submesh.shader_name.as_ref().filter(|it| !it.is_empty());
    let (Some(texture), Some(shader)) = (texture, shader) else {
      return Err(XrfError::invalid(format!(
        "Part {} names no texture and shader",
        submesh.index
      )));
    };
    let name: String = Self::format_name(texture, shader);

    if let Some(material) = self.materials.get(&name) {
      return Ok(*material);
    }

    let shown: Option<Index<Texture>> = self.show_texture(builder, texture)?;
    let material: Index<Material> = builder.push(Material {
      name: Some(name.clone()),
      pbr_metallic_roughness: PbrMetallicRoughness {
        base_color_texture: shown.map(|index| Info {
          index,
          tex_coord: 0,
          extensions: None,
          extras: Default::default(),
        }),
        // The format's default is a metal, which X-Ray has none of.
        metallic_factor: StrengthFactor(0.0),
        ..PbrMetallicRoughness::default()
      },
      ..Material::default()
    });

    self.materials.insert(name, material);

    Ok(material)
  }

  /// Names a material after what X-Ray calls its texture and shader: `wpn\wpn_ak74\models.model`.
  fn format_name(texture: &str, shader: &str) -> String {
    format!(
      "{}\\{}",
      texture.to_lowercase(),
      shader.to_lowercase().replace('\\', ".")
    )
  }

  /// Returns the document's texture for a reference, or `None` when the search does not hold it.
  fn show_texture(&mut self, builder: &mut GltfBuilder, reference: &str) -> XrfResult<Option<Index<Texture>>> {
    let key: String = reference.to_lowercase();

    if let Some(shown) = self.shown.get(&key) {
      return Ok(*shown);
    }

    let shown: Option<Index<Texture>> = match self.search.resolve(XrayAssetType::Dds, reference)?.into_asset() {
      Some(asset) => {
        let image: Index<Image> = builder.push(Image {
          buffer_view: None,
          mime_type: None,
          // An editor names a picture it writes after this.
          name: key.rsplit('\\').next().map(String::from),
          uri: Some(format_uri(&format!(
            "{}{}",
            self.to_root,
            asset.get_logical_path().as_str()
          ))),
          extensions: None,
          extras: Default::default(),
        });

        self.textures.push(asset);

        Some(builder.push(Texture {
          name: None,
          sampler: None,
          source: image,
          extensions: None,
          extras: Default::default(),
        }))
      }
      None => {
        self.missing.push(key.clone());

        None
      }
    };

    self.shown.insert(key, shown);

    Ok(shown)
  }
}
