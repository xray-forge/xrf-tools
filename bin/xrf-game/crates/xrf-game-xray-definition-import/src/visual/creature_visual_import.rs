use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_health::{ArmorDefinition, CreatureVisualDefinition};
use xrf_ltx::Ltx;

use crate::armor::bone_armor_import::BoneArmorImport;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::visual::imported_visual::ImportedVisual;
use crate::visual::visual_user_data::VisualUserData;

/// Import of the immunities and bone armour that visuals give stalkers through their user data, read as
/// `CAI_Stalker::net_Spawn` does.
#[derive(Debug)]
pub(crate) struct CreatureVisualImport<'a> {
  /// Visuals that name either, by the name of their definition.
  visuals: BTreeMap<String, ImportedVisual<'a>>,
}

impl<'a> CreatureVisualImport<'a> {
  /// File for visuals and their armour, under a tree's `definitions`.
  const PATH: &'static str = "creatures/visuals.ltx";

  /// Share of its power a stopped bullet keeps where a section has no `hit_fraction_npc` (`SBoneProtections::reload`).
  const HIT_FRACTION: f32 = 0.1;

  /// Finds the sections of `config` that `visuals` name, noting each that is missing. A visual whose `[immunities]`
  /// names none is a prop's or a car's, which holds their values itself.
  pub(crate) fn read(
    config: &'a ConfigReader<'a>,
    visuals: &'a [VisualUserData],
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Self {
    let mut import: Self = Self {
      visuals: BTreeMap::new(),
    };

    for VisualUserData { visual, sections } in visuals {
      let sections: &Ltx = match sections {
        Ok(sections) => &sections.ltx,
        Err(error) => {
          notes.push(DefinitionImportNote::of_section(
            visual,
            &format!("{error}, so it gives nothing"),
          ));

          continue;
        }
      };
      let mut find = |section: &str, key: &str| -> Option<ConfigSection<'a>> {
        let target: &str = sections.section(section)?.get(key)?;
        let found: Option<ConfigSection<'a>> = config.find(target.trim());

        if found.is_none() {
          notes.push(DefinitionImportNote::of_key(
            visual,
            key,
            format!("names [{}], which is missing, so it gives nothing", target.trim()),
          ));
        }

        found
      };
      let imported: ImportedVisual<'a> = ImportedVisual {
        name: visual,
        immunities: find("immunities", "immunities_sect"),
        protection: find("bone_protection", "bones_protection_sect"),
      };

      if imported.immunities.is_none() && imported.protection.is_none() {
        continue;
      }

      let name: String = CreatureVisualDefinition::get_name_of(visual);

      if let Some(first) = import.visuals.get(&name) {
        notes.push(DefinitionImportNote::of_section(
          visual,
          &format!("takes the same name as [{}], so it gives the same", first.name),
        ));
      } else {
        import.visuals.insert(name, imported);
      }
    }

    import
  }

  /// Lists the immunities sections that visuals name, one of them for each visual.
  pub(crate) fn list_immunities(&self) -> impl Iterator<Item = &'a str> {
    self
      .visuals
      .values()
      .filter_map(|visual| visual.immunities.map(ConfigSection::get_name))
  }

  /// Writes the visuals, each after the armour that none before it names. Their immunities are written with those of
  /// creatures.
  pub(crate) fn write(&self) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);
    let mut written: BTreeSet<&str> = BTreeSet::new();

    for (name, visual) in &self.visuals {
      let mut writer: DefinitionWriter = DefinitionWriter::new::<CreatureVisualDefinition>();

      if let Some(immunities) = visual.immunities {
        writer.write("immunities", SectionNames::get_name(immunities.get_name()));
      }

      if let Some(protection) = visual.protection {
        let armor: &str = &SectionNames::get_name(protection.get_name());

        writer.write("armor", armor);

        if written.insert(protection.get_name()) {
          text.push(armor, &Self::read_armor(protection));
        }
      }

      text.push(name, &writer.finish());
    }

    text
  }

  /// Reads a bone protection section (`SBoneProtections::reload`).
  fn read_armor(protection: ConfigSection<'_>) -> WrittenDefinition {
    let mut armor: DefinitionWriter = DefinitionWriter::new::<ArmorDefinition>();

    armor.write(
      "bullets.hit_fraction",
      protection.get_f32("hit_fraction_npc").unwrap_or(Self::HIT_FRACTION),
    );
    BoneArmorImport::write(&mut armor, protection);

    armor.finish()
  }
}
