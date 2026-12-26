/// Impostor atlas of a level, `level_lods.dds` and `level_lods_nm.dds`, as DXT5 files with mips.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelBuildImpostorAtlas {
  pub color: Vec<u8>,
  pub normal: Vec<u8>,
}
