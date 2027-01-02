use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderDaylight, RenderLighting, luminance};

use crate::lighting::srgb::authored_colour;

/// Real-world light for the physical light levels, from the height of the sun and the weather's own light, in lux.
///
/// It holds the illuminance of the sun or the moon through the atmosphere at normal incidence, and of the clear or
/// clouded sky on a level surface. The weather still decides how much sun its clouds let through, and the shape and
/// colour of its sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Daylight {
  /// Illuminance of the sun, or of the moon by night, at normal incidence, in lux and linear colour.
  pub sun: Vec3,
  /// Illuminance of the sky on a level surface, in lux.
  pub sky: f32,
}

impl Daylight {
  /// Illuminance of the sun above the atmosphere, in lux (the solar illuminance constant).
  const SUN_ILLUMINANCE: f32 = 128_000.0;
  /// Illuminance of the full moon above the atmosphere, in lux.
  const MOON_ILLUMINANCE: f32 = 0.3;
  /// Optical depth of the atmosphere at the zenith at about 680, 550 and 440 nm.
  ///
  /// The terms are Rayleigh scattering (Hillaire's coefficients over an 8 km scale height), the aerosol of a clear day
  /// (an optical depth of 0.1 at 550 nm, Ångström exponent 1.3) and ozone (Hillaire's absorption over its 15 km layer).
  const OPTICAL_DEPTH: Vec3 = Vec3::new(
    0.0464 + 0.0759 + 0.0098,
    0.1085 + 0.1 + 0.0282,
    0.2648 + 0.1337 + 0.0013,
  );
  /// Height of the sun at sunset, in degrees, below the geometric horizon.
  const SUNSET: f32 = -0.833;
  /// Illuminance of the clear sky on a level surface in lux, by the height of the sun in degrees.
  ///
  /// It runs from the starlight and airglow of a moonless night through the ends of the twilights (−18°, −12°, −6°) to
  /// the diffuse light under a high summer sun.
  const CLEAR_SKY: [(f32, f32); 12] = [
    (-18.0, 0.001),
    (-12.0, 0.008),
    (-6.0, 3.4),
    (-3.0, 60.0),
    (0.0, 400.0),
    (5.0, 3_500.0),
    (10.0, 6_500.0),
    (20.0, 10_500.0),
    (30.0, 13_500.0),
    (45.0, 16_500.0),
    (60.0, 18_000.0),
    (90.0, 19_500.0),
  ];
  /// Share by which an overcast sky is brighter than a clear one when the clouds hide the whole sun, then the share of
  /// the sky's light that heavy rain takes away.
  const OVERCAST_SKY: f32 = 0.3;
  const RAIN_SKY: f32 = 0.6;
  /// Illuminance of the moonlit sky as a share of the moon's.
  const MOONLIT_SKY: f32 = 0.05;

  /// Creates the light under `lighting`. `tint` moves the hue of the sun from the atmosphere's at zero to the weather's
  /// own at one.
  pub fn of(lighting: &RenderLighting, tint: f32) -> Self {
    let RenderDaylight {
      sun_elevation,
      is_moonlight,
      clear_level,
    } = lighting.daylight;
    let through_clouds: f32 = (lighting.sun_color.max_element() / clear_level).clamp(0.0, 1.0);
    let height: f32 = (-lighting.get_sun_direction().y).clamp(-1.0, 1.0).asin().to_degrees();
    let through: Vec3 = Self::get_transmittance(height);
    // By night without a moon neither shines.
    let (source, through_clouds): (f32, f32) = if is_moonlight {
      (Self::MOON_ILLUMINANCE, through_clouds)
    } else if sun_elevation > Self::SUNSET {
      (Self::SUN_ILLUMINANCE, through_clouds)
    } else {
      (0.0, 0.0)
    };
    let atmosphere: Vec3 = through * source * through_clouds;
    let sun: Vec3 = Self::tinted(
      atmosphere,
      authored_colour(lighting.sun_color.max(Vec3::ZERO), true),
      tint,
    );
    let day_sky: f32 = Self::get_clear_sky(sun_elevation)
      * if is_moonlight {
        1.0
      } else {
        1.0 + Self::OVERCAST_SKY * (1.0 - through_clouds)
      }
      * (1.0 - Self::RAIN_SKY * lighting.rain.map_or(0.0, |rain| rain.density.clamp(0.0, 1.0)));
    let moonlit_sky: f32 = if is_moonlight {
      Self::MOONLIT_SKY * luminance(atmosphere)
    } else {
      0.0
    };

    Self {
      sun,
      sky: day_sky + moonlit_sky,
    }
  }

  /// Returns the share of light that passes the atmosphere, by channel, from a source at `height` degrees: the optical
  /// depth along the air mass of Kasten and Young (1989). It is zero below the horizon.
  pub(crate) fn get_transmittance(height: f32) -> Vec3 {
    if height <= 0.0 {
      return Vec3::ZERO;
    }

    let air_mass: f32 = 1.0 / (height.to_radians().sin() + 0.50572 * (height + 6.07995).powf(-1.6364));

    (-Self::OPTICAL_DEPTH * air_mass).exp()
  }

  /// Returns the illuminance of the clear sky on a level surface, in lux, for the height of the sun in degrees,
  /// interpolated in the logarithm of the light.
  pub(crate) fn get_clear_sky(height: f32) -> f32 {
    let table: &[(f32, f32)] = &Self::CLEAR_SKY;
    let (first, last) = (table[0], table[table.len() - 1]);

    if height <= first.0 {
      return first.1;
    }

    if height >= last.0 {
      return last.1;
    }

    let after: usize = table.iter().position(|(at, _)| *at > height).unwrap_or(table.len() - 1);
    let ((low, below), (high, above)) = (table[after - 1], table[after]);
    let share: f32 = (height - low) / (high - low);

    (below.ln() + (above.ln() - below.ln()) * share).exp()
  }

  /// Returns the atmosphere's light with its hue moved to the weather's by `tint` and its luminance kept.
  fn tinted(atmosphere: Vec3, authored: Vec3, tint: f32) -> Vec3 {
    let strength: f32 = luminance(atmosphere);
    let tint: f32 = tint.clamp(0.0, 1.0);

    if strength <= 0.0 || tint <= 0.0 || luminance(authored) <= 0.0 {
      return atmosphere;
    }

    let hue = |colour: Vec3| colour / luminance(colour);

    hue(atmosphere).lerp(hue(authored), tint) * strength
  }
}
