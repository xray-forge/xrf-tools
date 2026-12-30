use std::path::{Path, PathBuf};

use serde::Serialize;
use xray_thm::ThmFile;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetSource, AssetTextureDescriptor};
use xrf_material::{XrayMaterialBumpInput, XrayMaterialDescriptor, XrayTextureScope};
use xrf_material_xray_import::XrayMaterialResolver;
use xrf_vfs::{XrayAsset, XrayAssetContainer, XrayAssetType, XrayLogicalPath, XrayRoots, XraySearch};

use crate::browse::TextureBumpPair;
use crate::describe::{TextureFiles, TextureSource};
use crate::edit::{TextureDescriptorForm, TextureEditTargets};

/// Everything the inspection panels show about one texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureDescription {
  pub source: TextureSource,
  /// Display name: the engine reference, or a standalone file's stem.
  pub reference: String,
  /// Roots the description was resolved in; later reads search the same ones.
  pub roots: XrayRoots,
  /// Resolved `.dds`, or `None` for a descriptor without a texture.
  pub texture: Option<XrayAsset>,
  /// Source of the texture's pixels: an asset of `roots`, or the path of a standalone file, which is never mounted.
  /// `None` for a descriptor without a texture.
  pub texture_source: Option<AssetSource>,
  /// Properties of the base texture file, when its bytes can be read.
  pub base: Option<AssetTextureDescriptor>,
  /// Material the renderer builds for this texture, or `None` for a file outside every tree.
  pub material: Option<XrayMaterialDescriptor>,
  /// Properties of the bound bump file, when the material binds one and its bytes can be read.
  pub bump: Option<AssetTextureDescriptor>,
  /// Properties of the bound bump companion file, under the same conditions.
  pub companion: Option<AssetTextureDescriptor>,
  /// Whether a `.thm` was found and parsed; otherwise the editor creates one.
  pub has_descriptor: bool,
  /// Editable fields of the descriptor, or the SDK's defaults for a new one.
  pub form: TextureDescriptorForm,
  /// Files an edit writes; absent for an archived texture.
  pub targets: Option<TextureEditTargets>,
  /// Pair the bump generator writes for this texture, as descriptor references.
  pub generated_bump: TextureBumpPair,
}

impl TextureDescription {
  /// Describes a texture through `roots`, centred on the file `source` names, if any.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, the search refuses the reference, or a file to write cannot be
  /// stamped.
  pub(crate) fn describe_in(assets: &AssetMountState, source: TextureSource, roots: XrayRoots) -> TauriResult<Self> {
    let roots: XrayRoots = roots.centred_on(source.physical_path());

    Self::describe(&assets.search(&roots)?, source, roots)
  }

  /// Describes a texture through the roots when it has an engine reference, and otherwise from its own path.
  ///
  /// # Errors
  ///
  /// Returns an error when the search refuses the reference, or a file to write cannot be stamped.
  pub(crate) fn describe(search: &XraySearch, source: TextureSource, roots: XrayRoots) -> TauriResult<Self> {
    match source.to_reference() {
      Some(reference) => Self::describe_in_roots(search, source, roots, reference),
      None => Self::describe_standalone(source, roots),
    }
  }

  /// Describes a texture with an engine reference through the roots.
  fn describe_in_roots(
    search: &XraySearch,
    source: TextureSource,
    roots: XrayRoots,
    reference: String,
  ) -> TauriResult<Self> {
    let texture: Option<XrayAsset> = search
      .resolve(XrayAssetType::Dds, &reference)
      .map_err(|error| format!("Rejected texture '{reference}': {error}"))?
      .get_asset()
      .cloned();
    let material: XrayMaterialDescriptor =
      XrayMaterialResolver::describe_texture(search, &XrayTextureScope::shared(), &reference);

    // Describes the file the engine binds for a half, declared or substituted.
    let describe_bound = |input: &XrayMaterialBumpInput| -> Option<AssetTextureDescriptor> {
      AssetTextureDescriptor::describe(search, input.resolution.get_asset()?)
    };

    let descriptor: Option<ThmFile> = material
      .descriptor
      .as_ref()
      .and_then(|asset| Self::read_descriptor(search, asset));

    Ok(Self {
      has_descriptor: descriptor.is_some(),
      form: TextureDescriptorForm::of(descriptor.as_ref()),
      targets: match &texture {
        Some(asset) => TextureEditTargets::of(asset, material.descriptor.as_ref())?,
        None => None,
      },
      base: texture
        .as_ref()
        .and_then(|asset| AssetTextureDescriptor::describe(search, asset)),
      texture_source: texture.as_ref().map(|asset| AssetSource::Asset {
        logical_path: asset.get_logical_path().as_str().to_owned(),
      }),
      bump: material.bump.as_ref().and_then(|bump| describe_bound(&bump.bump)),
      companion: material.bump.as_ref().and_then(|bump| describe_bound(&bump.companion)),
      material: Some(material),
      generated_bump: TextureBumpPair::generated_for(&reference),
      source,
      reference,
      roots,
      texture,
    })
  }

  /// Describes a file outside every X-Ray root, read straight from disk.
  ///
  /// Its directory is never mounted, since that would index everything below it for the life of the process.
  ///
  /// # Errors
  ///
  /// Returns an error when the source names no file path, or a file to write cannot be stamped.
  fn describe_standalone(source: TextureSource, roots: XrayRoots) -> TauriResult<Self> {
    let path: PathBuf = source
      .physical_path()
      .ok_or_else(|| String::from("A texture outside every root has to be named by a file path"))?
      .to_path_buf();

    let TextureFiles {
      texture: texture_path,
      descriptor: descriptor_path,
    } = TextureFiles::of(&path);
    let texture: Option<XrayAsset> = texture_path
      .is_file()
      .then(|| Self::find_loose_asset(&texture_path))
      .flatten();
    let descriptor: Option<ThmFile> = Self::read_descriptor_from_path(&descriptor_path);

    Ok(Self {
      has_descriptor: descriptor.is_some(),
      form: TextureDescriptorForm::of(descriptor.as_ref()),
      targets: Some(TextureEditTargets::of_paths(&descriptor_path, &texture_path)?),
      base: texture
        .as_ref()
        .and_then(|_| AssetTextureDescriptor::describe_path(&texture_path)),
      texture_source: texture
        .as_ref()
        .and_then(|_| texture_path.to_str())
        .map(|path| AssetSource::File { path: path.to_owned() }),
      generated_bump: TextureBumpPair::generated_for(&source.to_label()),
      reference: source.to_label(),
      material: None,
      bump: None,
      companion: None,
      source,
      roots,
      texture,
    })
  }

  /// Returns a loose file as the VFS would report it, rooted at its own directory.
  fn find_loose_asset(path: &Path) -> Option<XrayAsset> {
    let name: &str = path.file_name()?.to_str()?;

    Some(XrayAsset::new(
      XrayLogicalPath::new(name).ok()?,
      XrayAssetContainer::Directory {
        root: path.parent()?.to_path_buf(),
        relative_path: PathBuf::from(name),
      },
    ))
  }

  /// Reads a located `.thm`, or returns `None` when it cannot be read or parsed.
  fn read_descriptor(search: &XraySearch, asset: &XrayAsset) -> Option<ThmFile> {
    ThmFile::read_from_bytes(search.read_asset(asset).ok()?).ok()
  }

  /// Reads a `.thm` straight from disk, for a file outside every mount.
  fn read_descriptor_from_path(path: &Path) -> Option<ThmFile> {
    path.is_file().then(|| ThmFile::read_from_path(&path).ok()).flatten()
  }
}
