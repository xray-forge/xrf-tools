use crate::picture::LevelMapDdsSettings;

/// File format of a level map: a PNG, an uncompressed TGA as `CDemoRecord` writes, or a DDS as the game loads maps.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LevelMapFormat {
  Png,
  Tga,
  Dds(LevelMapDdsSettings),
}
