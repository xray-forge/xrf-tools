use xrf_error::XrfResult;
use xrf_ini::IniSection;

use crate::level::editable_level_value::EditableLevelValue;

/// Build parameters of a scene, `[build_params]` (`b_params::SaveLTX`, `LevelEditor/Engine/communicate.h`). The Build
/// copies the reserved fields into `build.prj` as they are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditableBuildParams {
  /// Largest angle between face normals that is smoothed, in degrees.
  pub smooth_angle: f32,
  /// Distance within which xrLC welds vertices, in metres; the editor's default is 0.005.
  pub weld_distance: f32,
  pub light_pixel_per_meter: f32,
  pub light_jitter_samples: u32,
  pub light_rms_zero: u32,
  pub light_rms: u32,
  pub light_quality: u16,
  /// Padding of `m_quality`, whatever memory left there: GSC's `labx8` holds 29795.
  pub light_quality_reserved: u16,
  /// `reserved_0` to `reserved_5`, whatever memory left there.
  pub reserved: [f32; Self::RESERVED_FLOATS],
}

impl EditableBuildParams {
  pub const SECTION: &str = "build_params";

  /// Number of reserved floats, `reserved_0` to `reserved_5`.
  pub const RESERVED_FLOATS: usize = 6;

  /// Parameters of a new level (`b_params::Init`, then `setHighQuality`), with zero reserved fields.
  pub const DEFAULT: Self = Self {
    smooth_angle: 75.0,
    weld_distance: 0.005,
    light_pixel_per_meter: 10.0,
    light_jitter_samples: 9,
    light_rms_zero: 4,
    light_rms: 4,
    light_quality: 1,
    light_quality_reserved: 0,
    reserved: [0.0; Self::RESERVED_FLOATS],
  };

  /// Reads the section. A missing reserved field reads as zero, as in an early decompiled scene.
  ///
  /// # Errors
  ///
  /// Returns an error naming the field that is missing or does not parse.
  pub fn read_from_section(section: &IniSection) -> XrfResult<Self> {
    let mut reserved: [f32; Self::RESERVED_FLOATS] = [0.0; Self::RESERVED_FLOATS];

    for (index, value) in reserved.iter_mut().enumerate() {
      let key: String = format!("reserved_{index}");

      if section.get(&key).is_some() {
        *value = section.get_parsed::<f32>(&key)?;
      }
    }

    Ok(Self {
      smooth_angle: section.get_parsed::<f32>("smooth_angle")?,
      weld_distance: section.get_parsed::<f32>("weld_distance")?,
      light_pixel_per_meter: section.get_parsed::<f32>("light_pixel_per_meter")?,
      light_jitter_samples: section.get_parsed::<u32>("light_jitter_samples")?,
      light_rms_zero: section.get_parsed::<u32>("light_rms_zero")?,
      light_rms: section.get_parsed::<u32>("light_rms")?,
      light_quality: section.get_parsed::<u16>("light_quality")?,
      light_quality_reserved: match section.get("light_quality_reserved") {
        Some(_) => section.get_parsed::<u16>("light_quality_reserved")?,
        None => 0,
      },
      reserved,
    })
  }

  /// Writes every field, reserved ones included, since the SDK's editor refuses a scene lacking one
  /// (`Can't find variable reserved_1 in [build_params]`).
  pub fn write_to_section(&self, section: &mut IniSection) {
    section.set("smooth_angle", EditableLevelValue::format_f32(self.smooth_angle));
    section.set("weld_distance", EditableLevelValue::format_f32(self.weld_distance));
    section.set(
      "light_pixel_per_meter",
      EditableLevelValue::format_f32(self.light_pixel_per_meter),
    );
    section.set("light_jitter_samples", self.light_jitter_samples.to_string());
    section.set("light_rms_zero", self.light_rms_zero.to_string());
    section.set("light_rms", self.light_rms.to_string());
    section.set("light_quality", self.light_quality.to_string());
    section.set("light_quality_reserved", self.light_quality_reserved.to_string());

    for (index, value) in self.reserved.iter().enumerate() {
      section.set(format!("reserved_{index}"), EditableLevelValue::format_f32(*value));
    }
  }
}
