use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionWriter;
use xrf_game_weapons::{WeaponAttachmentDefinition, WeaponAttribute};
use xrf_weapon::WeaponAddonKind;

use crate::entity::imported_references::ImportedReferences;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_sections::ObjectSections;
use crate::weapon::weapon_mount_import::WeaponMountImport;
use crate::weapon::weapon_sight_import::WeaponSightImport;

/// Import of what the attachments of a tree do to the guns they fit.
pub(crate) struct WeaponAttachmentImport;

impl WeaponAttachmentImport {
  /// File for what attachments do, under a tree's `definitions`.
  const PATH: &'static str = "weapons/attachments.ltx";

  /// Attribute that each key of a silencer's section scales, with the greatest factor X-Ray takes
  /// (`CWeaponMagazined::LoadSilencerKoeffs`).
  const SILENCER_KEYS: [(WeaponAttribute, &'static str, f32); 6] = [
    (WeaponAttribute::HitPower, "bullet_hit_power_k", 1.0),
    (WeaponAttribute::Impulse, "bullet_hit_impulse_k", 1.0),
    (WeaponAttribute::BulletSpeed, "bullet_speed_k", 1.0),
    (WeaponAttribute::Dispersion, "fire_dispersion_base_k", 3.0),
    (WeaponAttribute::Recoil, "cam_dispersion_k", 1.0),
    (WeaponAttribute::RecoilIncrement, "cam_dispersion_inc_k", 1.0),
  ];

  /// Writes what each silencer, scope and launcher of `items` that `mounts` has does, and adds each to `references`.
  /// A launcher's second attack is one of `launchers`, by its name.
  pub(crate) fn read_all(
    items: &ObjectSections<'_>,
    mounts: &WeaponMountImport,
    launchers: &BTreeSet<String>,
    references: &mut ImportedReferences,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    let silencers: BTreeSet<&str> = mounts.list_items_of(WeaponAddonKind::Silencer);
    let scopes: BTreeSet<&str> = mounts.list_items_of(WeaponAddonKind::Scope);

    let launching: BTreeSet<&str> = mounts
      .list_items_of(WeaponAddonKind::GrenadeLauncher)
      .into_iter()
      .filter(|name| launchers.contains(*name))
      .collect();

    for name in &(&silencers | &scopes) | &launching {
      let is_suppressing: bool = silencers.contains(name);
      let mut attachment: DefinitionWriter = DefinitionWriter::new::<WeaponAttachmentDefinition>();

      attachment.write("is_suppressing", is_suppressing);

      let has_sight: bool = scopes.contains(name)
        && items.find(name).is_some_and(|item| {
          WeaponSightImport {
            key: WeaponSightImport::KEY,
            section: item.section,
            is_scope: true,
          }
          .write(&mut attachment, notes)
        });

      if launching.contains(name) {
        attachment.start_part("");
        attachment.write("secondary", name);
      }

      if !is_suppressing && !has_sight && !launching.contains(name) {
        continue;
      }

      references.add(name, "weapon_attachment", name);
      text.push(name, &attachment.finish());
    }

    text
  }

  /// Returns what the silencer of `section` multiplies, each attribute with its factor, without those it leaves as they
  /// are.
  pub(crate) fn read_factors(section: ConfigSection<'_>) -> Vec<(&'static str, f32)> {
    Self::SILENCER_KEYS
      .into_iter()
      .filter_map(|(attribute, key, most)| {
        let factor: f32 = section.get_f32(key)?.clamp(0.0, most);

        (factor != 1.0).then_some((attribute.get_name(), factor))
      })
      .collect()
  }
}
