use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLighting, luminance};

use crate::lighting::srgb::authored_colour;

/// Real-world light for the physical light levels, from the weather's clock and its sun, in lux.
///
/// It holds the illuminance of the sun or the moon through the atmosphere at normal incidence, and of the clear or
/// clouded sky on a level surface. The weather still decides how much sun its clouds let through, which light is the
/// moon, and the shape and colour of its sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Daylight {
  /// Illuminance of the sun, or of the moon by night, at normal incidence, in lux and linear colour.
  pub sun: Vec3,
  /// Illuminance of the sky on a level surface, in lux.
  pub sky: f32,
}

impl Daylight {
  /// Latitude of the Zone, in degrees north.
  const LATITUDE: f32 = 51.4;
  /// Declination of the sun in degrees, from the noon of the shipped cycles at that latitude.
  ///
  /// `w_clear1` has its sun 53.4° up at 13:00, as in early May, which gives a sunrise at 05:43, at the end of the
  /// cycles' dawn.
  const DECLINATION: f32 = 14.8;
  /// Solar noon on the clock in hours, on summer time.
  const SOLAR_NOON: f32 = 13.0;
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
  /// Authored peak of a clear night's moon in the shipped cycles (`w_clear1`), against which the clouds are measured.
  const CLEAR_MOON: f32 = 0.09;

  /// Creates the light under `lighting`. `tint` moves the hue of the sun from the atmosphere's at zero to the weather's
  /// own at one.
  pub(crate) fn of(lighting: &RenderLighting, tint: f32) -> Self {
    let clock: f32 = Self::get_sun_elevation(lighting.time_of_day);
    let is_moon: bool = lighting
      .sky
      .sun
      .as_deref()
      .is_some_and(|sprite| sprite.to_ascii_lowercase().starts_with("moon"));
    // The share of the sun or moon that the weather lets through: the peak of the authored colour, which the shipped
    // cycles hold at one when clear, about a quarter when clouded and zero before sunrise.
    let peak: f32 = lighting.sun_color.max_element().max(0.0);
    let height: f32 = (-lighting.get_sun_direction().y).clamp(-1.0, 1.0).asin().to_degrees();
    let through: Vec3 = Self::get_transmittance(height);
    let (source, cloud): (f32, f32) = if is_moon {
      (Self::MOON_ILLUMINANCE, (peak / Self::CLEAR_MOON).min(1.0))
    } else if clock > Self::SUNSET {
      (Self::SUN_ILLUMINANCE, peak.min(1.0))
    } else {
      (0.0, 0.0)
    };
    let atmosphere: Vec3 = through * source * cloud;
    let sun: Vec3 = Self::tinted(
      atmosphere,
      authored_colour(lighting.sun_color.max(Vec3::ZERO), true),
      tint,
    );
    let day_sky: f32 = Self::get_clear_sky(clock)
      * if is_moon {
        1.0
      } else {
        1.0 + Self::OVERCAST_SKY * (1.0 - cloud)
      }
      * (1.0 - Self::RAIN_SKY * lighting.rain.map_or(0.0, |rain| rain.density.clamp(0.0, 1.0)));
    let moonlit_sky: f32 = if is_moon {
      Self::MOONLIT_SKY * luminance(atmosphere)
    } else {
      0.0
    };

    Self {
      sun,
      sky: day_sky + moonlit_sky,
    }
  }

  /// Returns the height of the sun in degrees at a time of day in seconds since midnight, by the Zone's latitude and
  /// the declination of the cycles.
  pub(crate) fn get_sun_elevation(time_of_day: f32) -> f32 {
    let (latitude, declination): (f32, f32) = (Self::LATITUDE.to_radians(), Self::DECLINATION.to_radians());
    let hour_angle: f32 = (15.0 * (time_of_day / 3600.0 - Self::SOLAR_NOON)).to_radians();

    (latitude.sin() * declination.sin() + latitude.cos() * declination.cos() * hour_angle.cos())
      .clamp(-1.0, 1.0)
      .asin()
      .to_degrees()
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
