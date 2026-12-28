use crate::texture::thm_texture_flag::ThmTextureFlag;

/// Use of a detail association, from the texture param flags (`TextureDescrManager.cpp:175`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThmDetailUsage {
  Diffuse,
  Bump,
  DiffuseAndBump,
}

impl ThmDetailUsage {
  /// Returns the flags that select this use, as [`ThmFile::used_detail_usage`](crate::ThmFile::used_detail_usage) reads
  /// them.
  pub const fn get_flags(self) -> &'static [ThmTextureFlag] {
    match self {
      Self::Diffuse => &[ThmTextureFlag::DiffuseDetail],
      Self::Bump => &[ThmTextureFlag::BumpDetail],
      Self::DiffuseAndBump => &[ThmTextureFlag::DiffuseDetail, ThmTextureFlag::BumpDetail],
    }
  }
}
