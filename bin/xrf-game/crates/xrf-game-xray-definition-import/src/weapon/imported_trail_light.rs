use xrf_game_definition::DefinitionWriter;

use crate::import::config_vector::ConfigVector;

/// Light that a projectile carries in flight.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ImportedTrailLight {
  pub(crate) color: ConfigVector,
  pub(crate) range: f32,
}

impl ImportedTrailLight {
  /// Writes the light as the part at `path`.
  pub(crate) fn write(self, path: &str, projectile: &mut DefinitionWriter) {
    projectile.start_part(path);
    projectile.write("color", self.color);
    projectile.write("range", self.range);
  }
}
