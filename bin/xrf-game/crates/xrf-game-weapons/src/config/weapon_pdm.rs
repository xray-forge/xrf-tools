use xrf_game_config::ConfigReader;

/// How a firearm scales its holder's own dispersion, `CWeapon::m_pdm`: the base, the factors of speed, of moving fast
/// and of crouching still or moving, and of firing buckshot.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponPdm {
  /// `PDM_disp_base`.
  pub base: f32,
  /// `PDM_disp_vel_factor`.
  pub velocity: f32,
  /// `PDM_disp_accel_factor`.
  pub acceleration: f32,
  /// `PDM_disp_crouch`.
  pub crouch: f32,
  /// `PDM_disp_crouch_no_acc`.
  pub crouch_still: f32,
  /// `PDM_disp_buckshot`, else 1.
  pub buckshot: f32,
}

impl Default for WeaponPdm {
  fn default() -> Self {
    Self {
      base: 1.0,
      velocity: 1.0,
      acceleration: 1.0,
      crouch: 1.0,
      crouch_still: 1.0,
      buckshot: 1.0,
    }
  }
}

impl WeaponPdm {
  /// Reads the keys as `CWeapon::Load` does, those it reads unconditionally issues when missing.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      base: section.require_or("PDM_disp_base", 1.0),
      velocity: section.require_or("PDM_disp_vel_factor", 1.0),
      acceleration: section.require_or("PDM_disp_accel_factor", 1.0),
      crouch: section.require_or("PDM_disp_crouch", 1.0),
      crouch_still: section.require_or("PDM_disp_crouch_no_acc", 1.0),
      buckshot: section.read_or("PDM_disp_buckshot", 1.0),
    }
  }
}
