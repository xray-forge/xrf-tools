use std::io::ErrorKind;
use std::ops::RangeInclusive;
use std::path::PathBuf;

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_math::EPS;
use xrf_text::XrayEncoding;
use xrf_vfs::{FsgameFile, XrayRoots, XraySearch};

use crate::report::LevelReport;

/// Console lighting, exposure and colour settings: the installation's `user.ltx` over the shipped defaults (the
/// extended tree's `default_controls.ltx`). `None` leaves a setting to the engine.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelConsoleDefaults {
  /// Whether the game ships console defaults.
  pub is_shipped: bool,
  /// `r2_tonemap`.
  pub is_tonemapped: Option<bool>,
  /// `r2_tonemap_amount`, `r2_tonemap_middlegray`, `r2_tonemap_lowlum` and `r2_tonemap_adaptation`.
  pub tonemap_amount: Option<f32>,
  pub tonemap_middle_gray: Option<f32>,
  pub tonemap_low_luminance: Option<f32>,
  pub tonemap_adaptation: Option<f32>,
  /// `r2_sun_lumscale`, `r2_sun_lumscale_hemi` and `r2_sun_lumscale_amb`.
  pub sun_scale: Option<f32>,
  pub hemi_scale: Option<f32>,
  pub ambient_scale: Option<f32>,
  /// `r__exposure`, `r__gamma`, `r__saturation` and `r__color_grading`.
  pub image_exposure: Option<f32>,
  pub image_gamma: Option<f32>,
  pub image_saturation: Option<f32>,
  pub color_grading: Option<[f32; 3]>,
  /// `r2_ls_bloom_threshold`, `r2_ls_bloom_kernel_g` and `r2_ls_bloom_kernel_scale`.
  pub bloom_threshold: Option<f32>,
  pub bloom_radius: Option<f32>,
  pub bloom_strength: Option<f32>,
}

impl LevelConsoleDefaults {
  /// Shipped console defaults, one command per line, which the extended tree copies into `user.ltx` on first run.
  const SHIPPED: &'static str = "configs/default_controls.ltx";

  /// Installation console file in the user data directory.
  const USER_CONSOLE: &'static str = "user.ltx";

  /// `fsgame.ltx` alias of the user data directory.
  const APP_DATA_ROOT: &'static str = "$app_data_root$";

  /// Reads the game's console: `user.ltx` over the shipped defaults, which fill commands it leaves out.
  ///
  /// # Errors
  ///
  /// Returns an error when the shipped file exists but cannot be read.
  pub(crate) fn read(search: &XraySearch, roots: &XrayRoots) -> XrfResult<Self> {
    let shipped: Self = Self::read_shipped(search)?;

    let Some(text) = Self::read_user_console(roots) else {
      return Ok(shipped);
    };

    Ok(Self::parse(&text).over(shipped))
  }

  /// Reads the shipped console defaults, without what the installation's user set; empty when the game ships none.
  ///
  /// # Errors
  ///
  /// Returns an error when the file exists but cannot be read.
  pub fn read_shipped(search: &XraySearch) -> XrfResult<Self> {
    let Some(asset) = search.find(Self::SHIPPED)? else {
      return Ok(Self::default());
    };
    let bytes: Vec<u8> = search.read_asset(&asset)?;

    Ok(Self {
      is_shipped: true,
      ..Self::parse(&XrayEncoding::WINDOWS_1251.decode(&bytes)?)
    })
  }

  /// Parses one drawing command, such as `r2_sun_lumscale 2.0`.
  ///
  /// # Errors
  ///
  /// Returns an error when it is none of the commands of these settings, its value is out of the command's range, or the
  /// text holds more than the command.
  pub fn parse_command(text: &str) -> XrfResult<Self> {
    let settings: Self = Self::parse(text);

    if settings == Self::default() || text.contains(['\n', '\r', ';']) {
      return Err(XrfError::invalid(format!(
        "'{text}' is not one lighting, exposure or colour command with a value in its range"
      )));
    }

    Ok(settings)
  }

  /// Parses a console file's drawing commands, such as `r2_sun_lumscale 2.0`. Invalid or out-of-range commands stay
  /// unset, as the engine keeps its value (`CCC_Float::Execute`).
  pub(crate) fn parse(text: &str) -> Self {
    let mut defaults: Self = Self::default();

    for line in text.lines() {
      let command: &str = line.split(';').next().unwrap_or_default().trim();
      let Some((name, value)) = command.split_once(char::is_whitespace) else {
        continue;
      };
      let value: &str = value.trim();
      let number = |range: RangeInclusive<f32>| Self::parse_number(value, &range);

      // Ranges registered in `xrRender_console.cpp`. Engines differ only in the lowest bloom kernel scale (vanilla 0.5,
      // extended 0.05), and only the extended engine has the `r__` commands.
      match name.to_ascii_lowercase().as_str() {
        "r2_tonemap" => defaults.is_tonemapped = Self::parse_switch(value),
        "r2_tonemap_amount" => defaults.tonemap_amount = number(0.0..=1.0),
        "r2_tonemap_middlegray" => defaults.tonemap_middle_gray = number(0.0..=2.0),
        "r2_tonemap_lowlum" => defaults.tonemap_low_luminance = number(0.0001..=1.0),
        "r2_tonemap_adaptation" => defaults.tonemap_adaptation = number(0.01..=10.0),
        "r2_sun_lumscale" => defaults.sun_scale = number(-1.0..=3.0),
        "r2_sun_lumscale_hemi" => defaults.hemi_scale = number(0.0..=3.0),
        "r2_sun_lumscale_amb" => defaults.ambient_scale = number(0.0..=3.0),
        "r__exposure" => defaults.image_exposure = number(0.5..=4.0),
        "r__gamma" => defaults.image_gamma = number(0.5..=2.2),
        "r__saturation" => defaults.image_saturation = number(0.0..=2.0),
        "r__color_grading" => defaults.color_grading = Self::parse_vector(value),
        "r2_ls_bloom_threshold" => defaults.bloom_threshold = number(0.0..=1.0),
        "r2_ls_bloom_kernel_g" => defaults.bloom_radius = number(1.0..=7.0),
        "r2_ls_bloom_kernel_scale" => defaults.bloom_strength = number(0.05..=2.0),
        _ => {}
      }
    }

    defaults
  }

  /// Parses a console number within `range` widened by `EPS`, as the engine does; `None` outside it or for NaN.
  fn parse_number(value: &str, range: &RangeInclusive<f32>) -> Option<f32> {
    value
      .parse::<f32>()
      .ok()
      .filter(|number| *number >= range.start() - EPS && *number <= range.end() + EPS)
  }

  /// Reads the `user.ltx` of the first installation the roots belong to, located through its `fsgame.ltx`. `None` for
  /// bare data directories or unrun games; an unreadable file is logged.
  fn read_user_console(roots: &XrayRoots) -> Option<String> {
    // todo: Read an Enhanced Edition's `user.ltx`, which is at its installation root; its fsgame file does not declare
    // `$app_data_root$`.
    let installation: PathBuf = roots.list_installations().into_iter().next()?;
    let path: PathBuf = FsgameFile::read(&installation)
      .inspect_err(|error| LevelReport::unreadable_console(&installation, error))
      .ok()?
      .resolve(Self::APP_DATA_ROOT)?
      .join(Self::USER_CONSOLE);
    let bytes: Vec<u8> = match xrf_fs::read(&path) {
      Ok(bytes) => bytes,
      Err(error) if error.kind() == ErrorKind::NotFound => return None,
      Err(error) => {
        LevelReport::unreadable_console(&path, &error);

        return None;
      }
    };

    XrayEncoding::WINDOWS_1251
      .decode(&bytes)
      .inspect_err(|error| LevelReport::unreadable_console(&path, error))
      .ok()
      .inspect(|_| LevelReport::console_read(&path))
  }

  /// Parses a console switch: `on`, `off`, `1` or `0`.
  fn parse_switch(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
      "on" | "1" | "true" => Some(true),
      "off" | "0" | "false" => Some(false),
      _ => None,
    }
  }

  /// Parses a console colour `(r, g, b)` with channels in `0..=1`, as for `r__color_grading`.
  fn parse_vector(value: &str) -> Option<[f32; 3]> {
    let parts: Vec<f32> = value
      .trim_matches(|it| it == '(' || it == ')')
      .split(',')
      .map(|it| it.trim().parse::<f32>())
      .collect::<Result<_, _>>()
      .ok()?;

    parts
      .try_into()
      .ok()
      .filter(|parts: &[f32; 3]| parts.iter().all(|part| (0.0..=1.0).contains(part)))
  }

  /// Returns these settings with those left unset taken from `base`.
  #[must_use]
  pub fn over(self, base: Self) -> Self {
    Self {
      is_shipped: self.is_shipped || base.is_shipped,
      is_tonemapped: self.is_tonemapped.or(base.is_tonemapped),
      tonemap_amount: self.tonemap_amount.or(base.tonemap_amount),
      tonemap_middle_gray: self.tonemap_middle_gray.or(base.tonemap_middle_gray),
      tonemap_low_luminance: self.tonemap_low_luminance.or(base.tonemap_low_luminance),
      tonemap_adaptation: self.tonemap_adaptation.or(base.tonemap_adaptation),
      sun_scale: self.sun_scale.or(base.sun_scale),
      hemi_scale: self.hemi_scale.or(base.hemi_scale),
      ambient_scale: self.ambient_scale.or(base.ambient_scale),
      image_exposure: self.image_exposure.or(base.image_exposure),
      image_gamma: self.image_gamma.or(base.image_gamma),
      image_saturation: self.image_saturation.or(base.image_saturation),
      color_grading: self.color_grading.or(base.color_grading),
      bloom_threshold: self.bloom_threshold.or(base.bloom_threshold),
      bloom_radius: self.bloom_radius.or(base.bloom_radius),
      bloom_strength: self.bloom_strength.or(base.bloom_strength),
    }
  }
}
