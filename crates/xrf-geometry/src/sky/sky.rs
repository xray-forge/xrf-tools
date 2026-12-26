use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::sky::heading_pitch::HeadingPitch;
use crate::sky::hemisphere::Hemisphere;
use crate::sky::sky_light::SkyLight;

/// The sky and the sun the Level Editor generates for a build from the level options, at a quality of 0 to 3
/// (`SceneBuilder::BuildHemiLights`, `BuildSun`), lit under the `$hemi` and `$sun` layers. A level compile at a draft
/// quality generates them again the same way.
pub struct Sky;

impl Sky {
  /// Total energy of the sky (`xrHemisphereBuild(quality, 2.f, ...)`).
  pub(crate) const HEMI_ENERGY: f32 = 2.0;

  /// The sun's spread, three degrees (`deg2rad(3.f)`).
  pub(crate) const SUN_DISPERSION_DEGREES: f32 = 3.0;

  /// Returns the sky of `quality`: one light for each hemisphere direction, sharing `Self::HEMI_ENERGY`. Quality 0 is a
  /// single light of energy 1 straight down, and a quality above 3 has no light.
  pub fn get_hemisphere(quality: u8) -> Vec<SkyLight> {
    if quality == 0 {
      return vec![SkyLight {
        direction: Vector3d::new(0.0, -1.0, 0.0),
        energy: 1.0,
      }];
    }

    Hemisphere::get_lights(quality, Self::HEMI_ENERGY)
  }

  /// Returns the sun of `quality` along `angles`: a square of 1, 3, 4 or 7 lights a side, sharing an energy of 1.
  ///
  /// As in the shipped editor, the samples meant to spread over `Self::SUN_DISPERSION_DEGREES` close on one direction.
  ///
  /// # Errors
  ///
  /// Returns an error for a quality above 3, which the editor's build throws on.
  pub fn get_sun(quality: u8, angles: &HeadingPitch) -> XrfResult<Vec<SkyLight>> {
    let samples: u16 = match quality {
      0 => 1,
      1 => 3,
      2 => 4,
      3 => 7,
      _ => {
        return Err(XrfError::invalid(format!(
          "Sun quality {quality} is not one the build knows"
        )));
      }
    };
    let energy: f32 = 1.0 / f32::from(samples * samples);
    let dispersion: f32 = Self::SUN_DISPERSION_DEGREES.to_radians();
    let step: f32 = dispersion / f32::from(samples);
    let (pitch_from, heading_from) = (angles.pitch - dispersion / 2.0, angles.heading - dispersion / 2.0);
    // The source's `float x = mn_x+x*da;` reads the variable it declares, so each sample starts from the one before,
    // the first from zero, and the heading carries across rows. The shipped `l01_test`'s `build.prj` holds exactly
    // these.
    let (mut sample_pitch, mut sample_heading): (f32, f32) = (0.0, 0.0);
    let mut lights: Vec<SkyLight> = Vec::with_capacity(usize::from(samples * samples));

    for _ in 0..samples {
      sample_pitch = pitch_from + sample_pitch * step;

      for _ in 0..samples {
        sample_heading = heading_from + sample_heading * step;
        lights.push(SkyLight {
          direction: HeadingPitch {
            heading: sample_heading,
            pitch: sample_pitch,
          }
          .get_direction(),
          energy,
        });
      }
    }

    Ok(lights)
  }
}
