use xrf_renderer_contract::RenderDaylight;

/// Real sun and moon over the Zone at the weather's time of day.
pub(crate) struct WeatherDaylight;

impl WeatherDaylight {
  /// Latitude of the Zone, in degrees north.
  const LATITUDE: f32 = 51.4;
  /// Declination of the sun in degrees, from the noon of the shipped cycles at that latitude.
  ///
  /// `w_clear1` has its sun 53.4° up at 13:00, as in early May, which gives a sunrise at 05:43, at the end of the
  /// cycles' dawn.
  const DECLINATION: f32 = 14.8;
  /// Solar noon on the clock in hours, on summer time.
  const SOLAR_NOON: f32 = 13.0;
  /// Authored peak of a clear day's sun and of a clear night's moon in the shipped cycles (`w_clear1`).
  const CLEAR_SUN: f32 = 1.0;
  const CLEAR_MOON: f32 = 0.09;

  /// Returns the daylight at a time of day in seconds since midnight, under the lens flare `sun` that the keyframe
  /// names, which tells its sun from its moon.
  pub(crate) fn of(time_of_day: f32, sun: Option<&str>) -> RenderDaylight {
    let is_moonlight: bool = sun.is_some_and(|sun| sun.to_ascii_lowercase().starts_with("moon"));

    RenderDaylight {
      sun_elevation: Self::get_sun_elevation(time_of_day),
      is_moonlight,
      clear_level: if is_moonlight {
        Self::CLEAR_MOON
      } else {
        Self::CLEAR_SUN
      },
    }
  }

  /// Returns the height of the sun in degrees at a time of day in seconds since midnight.
  pub(crate) fn get_sun_elevation(time_of_day: f32) -> f32 {
    let (latitude, declination): (f32, f32) = (Self::LATITUDE.to_radians(), Self::DECLINATION.to_radians());
    let hour_angle: f32 = (15.0 * (time_of_day / 3600.0 - Self::SOLAR_NOON)).to_radians();

    (latitude.sin() * declination.sin() + latitude.cos() * declination.cos() * hour_angle.cos())
      .clamp(-1.0, 1.0)
      .asin()
      .to_degrees()
  }
}
