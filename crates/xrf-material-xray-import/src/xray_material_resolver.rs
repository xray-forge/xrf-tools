use std::sync::Arc;

use xray_chunk::ChunkReader;
use xray_thm::{ThmBumpChunk, ThmBumpMode, ThmDetailUsage, ThmFile, ThmMaterialChunk, ThmTextureType};
use xrf_error::XrfResult;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayResolution, XraySearch};

use crate::descriptor::{
  XrayBumpFallback, XrayBumpMode, XrayBumpNaming, XrayBumpOutcome, XrayDetailUsage, XrayMaterialBump,
  XrayMaterialBumpInput, XrayMaterialDeclaration, XrayMaterialDescriptor, XrayMaterialDetail,
};
use crate::texture::XrayTextureScope;

/// Reads a texture's descriptor and resolves the textures the renderer would bind from it.
pub struct XrayMaterialResolver;

impl XrayMaterialResolver {
  /// Path of the texture specification file, `textures.ltx` under `$game_textures$`, as `CTextureDescrMngr::LoadLTX`
  /// looks for it (`TextureDescrManager.cpp:37`).
  pub const TEXTURES_LTX_LOGICAL_PATH: &'static str = "textures\\textures.ltx";

  /// Finds the `textures.ltx` the engine would load beside the descriptors, when a root has one.
  pub fn find_textures_ltx(search: &XraySearch) -> Option<XrayAsset> {
    search.find(Self::TEXTURES_LTX_LOGICAL_PATH).ok().flatten()
  }

  /// Describes the material of a texture by its engine reference, as the renderer sees it within `scope`.
  ///
  /// `LoadTHM` reads the shared descriptors first, then the level's over them (`TextureDescrManager.cpp`).
  pub fn describe_texture(search: &XraySearch, scope: &XrayTextureScope, reference: &str) -> XrayMaterialDescriptor {
    let shared: Option<XrayMaterialDescriptor> = search
      .resolve(XrayAssetType::Thm, reference)
      .ok()
      .and_then(|resolution| resolution.get_asset().cloned())
      .map(|asset| Self::describe_within(search, scope, &asset));
    let level: Option<XrayMaterialDescriptor> = scope
      .find_beside_level(search, XrayAssetType::Thm, reference)
      .and_then(|resolution| resolution.get_asset().cloned())
      .map(|asset| Self::describe_within(search, scope, &asset));

    match (level, shared) {
      (Some(level), Some(shared)) => Self::layer(level, shared),
      (Some(described), None) | (None, Some(described)) => described,
      (None, None) => XrayMaterialDescriptor::undeclared(),
    }
  }

  /// Describes the material of a located descriptor, outside any level.
  pub fn describe_descriptor(search: &XraySearch, descriptor: &XrayAsset) -> XrayMaterialDescriptor {
    Self::describe_within(search, &XrayTextureScope::shared(), descriptor)
  }

  /// Describes the material of a located descriptor that was already read, outside any level.
  pub fn describe_read_descriptor(
    search: &XraySearch,
    descriptor: &XrayAsset,
    file: &XrfResult<Arc<ThmFile>>,
  ) -> XrayMaterialDescriptor {
    Self::describe_read(search, &XrayTextureScope::shared(), descriptor, file)
  }

  /// Combines the two descriptors of one texture as `LoadTHM` does when it reads the level's after the shared one.
  ///
  /// A level descriptor skipped for its type changes nothing. Any other replaces the bump and the material, and
  /// replaces a live detail only when it names a live one itself.
  fn layer(level: XrayMaterialDescriptor, shared: XrayMaterialDescriptor) -> XrayMaterialDescriptor {
    if level.is_engine_skipped() {
      return shared;
    }

    if level.is_unreadable() || level.is_detail_associated() || !shared.is_detail_associated() {
      return level;
    }

    XrayMaterialDescriptor {
      detail: shared.detail,
      ..level
    }
  }

  /// Reads and describes a located descriptor, resolving its textures within `scope`.
  fn describe_within(search: &XraySearch, scope: &XrayTextureScope, descriptor: &XrayAsset) -> XrayMaterialDescriptor {
    Self::describe_read(search, scope, descriptor, &Self::read_descriptor(search, descriptor))
  }

  /// Describes a descriptor that was already read, resolving its textures within `scope`.
  fn describe_read(
    search: &XraySearch,
    scope: &XrayTextureScope,
    descriptor: &XrayAsset,
    file: &XrfResult<Arc<ThmFile>>,
  ) -> XrayMaterialDescriptor {
    let file: &ThmFile = match file {
      Ok(file) => file,
      Err(error) => {
        return XrayMaterialDescriptor::flat(
          Some(descriptor.clone()),
          XrayMaterialDeclaration::Unreadable {
            reason: error.to_string(),
          },
        );
      }
    };

    if !file.is_described_by_engine() {
      let texture_type: ThmTextureType = file.texture_type();

      return XrayMaterialDescriptor::flat(
        Some(descriptor.clone()),
        XrayMaterialDeclaration::TypeDisqualified {
          texture_type: texture_type.into(),
          label: texture_type.label(),
          declared_bump: file.used_bump_name().map(str::to_owned),
        },
      );
    }

    let declaration: XrayMaterialDeclaration = Self::declare_bump(file.bump.as_ref());
    let bump: Option<XrayMaterialBump> = Self::resolve_bump(search, scope, &declaration, file.bump.as_ref());
    let outcome: XrayBumpOutcome = bump.as_ref().map_or(XrayBumpOutcome::Flat, |bump| {
      XrayBumpOutcome::of_pair(&bump.bump.resolution, &bump.companion.resolution)
    });

    XrayMaterialDescriptor {
      descriptor: Some(descriptor.clone()),
      declaration,
      bump,
      outcome,
      detail: Self::describe_detail(file),
      material: Self::describe_material(file.material.unwrap_or_default()),
    }
  }

  /// Returns `float(tp.material) + tp.material_weight`, or the default for a weight that is no number. The caller
  /// passes defaults for a missing chunk.
  fn describe_material(chunk: ThmMaterialChunk) -> f32 {
    if chunk.weight.is_finite() {
      u32::from(chunk.material) as f32 + chunk.weight
    } else {
      XrayMaterialDescriptor::DEFAULT_MATERIAL
    }
  }

  /// Reads and parses a located descriptor through the search's cache.
  pub fn read_descriptor(search: &XraySearch, descriptor: &XrayAsset) -> XrfResult<Arc<ThmFile>> {
    search.read_parsed(descriptor, |bytes| {
      ThmFile::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
    })
  }

  /// Returns the detail a descriptor names, whether or not a flag makes the engine apply it.
  fn describe_detail(file: &ThmFile) -> Option<XrayMaterialDetail> {
    file
      .detail
      .as_ref()
      .filter(|detail| !detail.name.is_empty())
      .map(|detail| XrayMaterialDetail {
        name: detail.name.clone(),
        scale: detail.scale,
        usage: file.used_detail_usage().map(Self::get_detail_usage),
      })
  }

  /// Returns the use of a detail texture by the two flags of a descriptor.
  const fn get_detail_usage(usage: ThmDetailUsage) -> XrayDetailUsage {
    match usage {
      ThmDetailUsage::Diffuse => XrayDetailUsage::Diffuse,
      ThmDetailUsage::Bump => XrayDetailUsage::Bump,
      ThmDetailUsage::DiffuseAndBump => XrayDetailUsage::DiffuseAndBump,
    }
  }

  /// Returns the bump mode of a chunk value, or `None` for the values that declare no bump.
  const fn find_bump_mode(mode: ThmBumpMode) -> Option<XrayBumpMode> {
    match mode {
      ThmBumpMode::Use => Some(XrayBumpMode::Use),
      ThmBumpMode::UseParallax => Some(XrayBumpMode::Parallax),
      _ => None,
    }
  }

  /// Returns the declaration of a bump chunk, as the engine reads it.
  fn declare_bump(chunk: Option<&ThmBumpChunk>) -> XrayMaterialDeclaration {
    let Some(chunk) = chunk else {
      return XrayMaterialDeclaration::NoBumpChunk;
    };

    let Some(mode) = Self::find_bump_mode(chunk.mode) else {
      return XrayMaterialDeclaration::Disabled {
        mode: chunk.mode.into(),
      };
    };

    if chunk.name.is_empty() {
      return XrayMaterialDeclaration::EmptyName { mode };
    }

    XrayMaterialDeclaration::Declared {
      mode,
      name: chunk.name.clone(),
    }
  }

  /// Resolves the pair of a declared bump, or returns `None` for any other declaration.
  fn resolve_bump(
    search: &XraySearch,
    scope: &XrayTextureScope,
    declaration: &XrayMaterialDeclaration,
    chunk: Option<&ThmBumpChunk>,
  ) -> Option<XrayMaterialBump> {
    let XrayMaterialDeclaration::Declared { mode, name } = declaration else {
      return None;
    };
    let companion: String = XrayBumpNaming::companion_of(name);

    Some(XrayMaterialBump {
      mode: *mode,
      virtual_height: chunk?.virtual_height,
      bump: Self::resolve_input(search, scope, name.clone(), XrayBumpFallback::for_bump(name)),
      companion: Self::resolve_input(
        search,
        scope,
        companion.clone(),
        XrayBumpFallback::for_companion(&companion),
      ),
    })
  }

  /// Describes one bump texture and what it resolves to.
  fn resolve_input(
    search: &XraySearch,
    scope: &XrayTextureScope,
    reference: String,
    fallback: XrayBumpFallback,
  ) -> XrayMaterialBumpInput {
    let resolution: XrayResolution =
      Self::resolve_with_fallback(search, scope, &reference, fallback).unwrap_or_else(|error| {
        XrayResolution::Rejected {
          reason: error.to_string(),
        }
      });

    XrayMaterialBumpInput { reference, resolution }
  }

  /// Resolves one texture of a bump pair as `texture_load` does, with `fallback` in its place when it is missing.
  ///
  /// A `_bump` name that the shared tree lacks gets the dummy, even when the level has a copy.
  fn resolve_with_fallback(
    search: &XraySearch,
    scope: &XrayTextureScope,
    reference: &str,
    fallback: XrayBumpFallback,
  ) -> XrfResult<XrayResolution> {
    let shared: XrayResolution = search.resolve_with_fallback(XrayAssetType::Dds, reference, fallback.reference())?;

    if XrayBumpNaming::carries_marker(reference) && !matches!(shared, XrayResolution::Resolved { .. }) {
      return Ok(shared);
    }

    Ok(
      scope
        .find_beside_level(search, XrayAssetType::Dds, reference)
        .unwrap_or(shared),
    )
  }
}
