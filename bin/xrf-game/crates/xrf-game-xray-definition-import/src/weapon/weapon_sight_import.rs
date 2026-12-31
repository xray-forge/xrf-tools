use xrf_game_contract::PlayerLens;
use xrf_game_definition::DefinitionWriter;

use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;

/// Import of the sight of a gun or of a scope.
///
/// X-Ray gives what a sight magnifies as an angle of view under one key, a gun for its open sights and a scope for
/// its lens. Here it is a magnification, which is the same whatever the view's own angle.
pub(crate) struct WeaponSightImport<'a> {
  pub(crate) section: ConfigSection<'a>,
  /// Whether it is a scope, which may zoom.
  pub(crate) is_scope: bool,
  /// Key of what it magnifies, [`Self::KEY`] but for a rocket launcher.
  pub(crate) key: &'static str,
}

impl WeaponSightImport<'_> {
  /// Key of what a sight magnifies.
  pub(crate) const KEY: &'static str = "scope_zoom_factor";

  /// Degrees of the aimed view for each unit of a factor (`CActor::currentFOV`).
  const FACTOR_DEGREES: f32 = 0.75;

  /// Share of the way from the player's view to the full zoom that a sight zoomed out keeps (`GetZoomData`).
  const LEAST_ZOOM: f32 = 0.3;

  /// Writes the sight to `definition` and returns whether there is one, which a section without a factor has not.
  ///
  /// X-Ray requires the key, so a missing one is noted. A factor of 0 is no sight.
  pub(crate) fn write(&self, definition: &mut DefinitionWriter, notes: &mut Vec<DefinitionImportNote>) -> bool {
    let Some(factor) = self.section.get_f32(self.key) else {
      notes.push(DefinitionImportNote::of_key(
        self.section.get_name(),
        self.key,
        "is missing, so its sight magnifies nothing",
      ));

      return false;
    };

    if factor <= 0.0 {
      return false;
    }

    let magnification: f32 = Self::get_magnification(factor);

    definition.start_part("sight");
    definition.write("magnification", magnification);

    if self.is_scope && self.section.get_bool("scope_dynamic_zoom") == Some(true) {
      let widest: f32 = PlayerLens::FIELD_OF_VIEW - (PlayerLens::FIELD_OF_VIEW - factor) * Self::LEAST_ZOOM;
      let least: f32 = Self::get_magnification(widest);

      if least < magnification {
        definition.write("zoom.least_magnification", least);
      }
    }

    true
  }

  /// Returns the magnification of the view that `factor` gives, to two digits past the point, never below 1.
  fn get_magnification(factor: f32) -> f32 {
    let tangent = |degrees: f32| (degrees.to_radians() / 2.0).tan();
    let magnification: f32 = tangent(PlayerLens::FIELD_OF_VIEW) / tangent(factor * Self::FACTOR_DEGREES);

    ((magnification * 100.0).round() / 100.0).max(1.0)
  }
}
