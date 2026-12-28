use serde::Serialize;
use xray_gamemtl::GameMtlFile;
use xrf_error::XrfResult;

use crate::describe::gamemtl::archive_game_mtl_material::ArchiveGameMtlMaterial;
use crate::describe::gamemtl::archive_game_mtl_property::ArchiveGameMtlProperty;
use crate::describe::source::ArchiveDescribeSource;

/// Description of the game material library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveGameMtlDescription {
  pub version: u16,
  pub materials: Vec<ArchiveGameMtlMaterial>,
  /// Number of material pairs, which decide the sounds and effects where two materials meet.
  pub pairs: usize,
  /// Number of pairs with a parent pair, from which the editor takes their unset properties.
  pub inheriting_pairs: usize,
  /// Properties the pairs declare, with the number of pairs that declare each.
  pub properties: Vec<ArchiveGameMtlProperty>,
}

impl ArchiveGameMtlDescription {
  /// Reads the material library of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a material library.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: GameMtlFile = GameMtlFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      version: file.version,
      pairs: file.pairs.len(),
      inheriting_pairs: file.get_inheriting_pairs_count(),
      properties: ArchiveGameMtlProperty::of_all(&file.pairs),
      materials: ArchiveGameMtlMaterial::of_all(&file.materials),
    })
  }
}
