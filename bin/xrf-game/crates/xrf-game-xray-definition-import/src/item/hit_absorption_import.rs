use xray_gamemtl::{GameMtlFile, GameMtlVersion};

use crate::damage::hit_type::HitType;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;

/// Import of an artefact's `hit_absorbation_sect`, the power it takes off each hit type (`CArtefact::Load`).
///
/// The amounts have the keys of immunities, but are no factors: `CActor::HitArtefactsOnBelt` subtracts them.
pub(crate) struct HitAbsorptionImport;

impl HitAbsorptionImport {
  /// Key of the section of an artefact's amounts.
  const SECTION: &'static str = "hit_absorbation_sect";

  /// Returns each protection that the artefact `name` of `section` gives, by its attribute, with the power it takes off
  /// a hit.
  ///
  /// Shadow of Chernobyl writes an amount as what is left of 1, so its 1 takes nothing off. A tree without a material
  /// library is of no known `game`, and its amounts are read as the later games', as X-Ray does, with one note.
  pub(crate) fn read<'c>(
    config: &'c ConfigReader<'c>,
    name: &str,
    section: ConfigSection<'_>,
    game: Option<GameMtlVersion>,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Vec<(String, f32)> {
    let Some(target) = section
      .get(Self::SECTION)
      .map(str::trim)
      .filter(|target| !target.is_empty())
    else {
      return Vec::new();
    };
    let Some(amounts) = config.find(target) else {
      notes.push(DefinitionImportNote::of_key(
        name,
        Self::SECTION,
        format!("names [{target}], which is missing, so the artefact takes nothing off hits"),
      ));

      return Vec::new();
    };

    if game.is_none() {
      let note: DefinitionImportNote = DefinitionImportNote::of_section(
        GameMtlFile::FILE_NAME,
        "the tree holds no such file to tell its game, so what artefacts take off hits is read as Call of Pripyat's",
      );

      if !notes.contains(&note) {
        notes.push(note);
      }
    }

    HitType::ALL
      .into_iter()
      .filter_map(|HitType { key, damage_type }| {
        let amount: f32 = amounts.get_f32(&format!("{key}_immunity"))?;
        let amount: f32 = if game == Some(GameMtlVersion::ShadowOfChernobyl) {
          1.0 - amount
        } else {
          amount
        };

        (amount != 0.0).then(|| (format!("protection_{damage_type}"), amount))
      })
      .collect()
  }
}
