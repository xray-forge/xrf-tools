use std::sync::Arc;

use xrf_material::MaterialNormalMap;
use xrf_renderer_contract::RenderAssetSource;

use crate::scene::texture::texture_mip_policy::TextureMipPolicy;
use crate::scene::texture::texture_role::TextureRole;

/// Request for a texture's slot: its reference in `source`, its use and which of its mips the user needs.
#[derive(Clone, Copy)]
pub(super) struct TextureRequest<'a> {
  pub(super) reference: &'a str,
  pub(super) role: TextureRole,
  /// Normal map that a height is derived from when it has no file of its own; `None` for any other texture.
  pub(super) normal_map: Option<&'a MaterialNormalMap>,
  pub(super) policy: TextureMipPolicy,
  pub(super) source: &'a Arc<dyn RenderAssetSource>,
}
