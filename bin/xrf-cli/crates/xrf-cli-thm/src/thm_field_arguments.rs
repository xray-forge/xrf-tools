use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, value_parser};
use xray_thm::{
  ThmBumpMode, ThmFormat, ThmMaterial, ThmMipFilter, ThmTextureEdit, ThmTextureFlag, ThmTextureFlags, ThmTextureType,
};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_error::{XrfError, XrfResult};

/// Descriptor field flags shared by `xray-thm write` and `xray-thm set-field`.
///
/// clap knows every choice, so a misspelt value is a usage error.
pub(crate) struct ThmFieldArguments;

impl ThmFieldArguments {
  /// Group of every field flag; `xray-thm set-field` requires one member.
  pub(crate) const GROUP: &'static str = "fields";

  const TEXTURE_TYPE: &'static str = "texture-type";
  const FORMAT: &'static str = "format";
  const MIP_FILTER: &'static str = "mip-filter";
  const BUMP_MODE: &'static str = "bump-mode";
  const BUMP_NAME: &'static str = "bump-name";
  const DETAIL_NAME: &'static str = "detail-name";
  const DETAIL_SCALE: &'static str = "detail-scale";
  const MATERIAL: &'static str = "material";
  const MATERIAL_WEIGHT: &'static str = "material-weight";
  const BORDER_COLOR: &'static str = "border-color";
  const FADE_COLOR: &'static str = "fade-color";
  const FADE_AMOUNT: &'static str = "fade-amount";
  const FADE_DELAY: &'static str = "fade-delay";
  const EXT_NORMAL_MAP: &'static str = "ext-normal-map";
  const VIRTUAL_HEIGHT: &'static str = "virtual-height";
  const SET_FLAG: &'static str = "set-flag";
  const CLEAR_FLAG: &'static str = "clear-flag";

  /// Texture types the SDK names, with their command-line names.
  const TEXTURE_TYPES: [ArgumentChoice<ThmTextureType>; 5] = [
    ArgumentChoice::new("image", ThmTextureType::Image),
    ArgumentChoice::new("cube-map", ThmTextureType::CubeMap),
    ArgumentChoice::new("bump-map", ThmTextureType::BumpMap),
    ArgumentChoice::new("normal-map", ThmTextureType::NormalMap),
    ArgumentChoice::new("terrain", ThmTextureType::Terrain),
  ];

  /// Formats the SDK names, in its declaration order.
  const FORMATS: [ArgumentChoice<ThmFormat>; 14] = [
    ArgumentChoice::new("dxt1", ThmFormat::Dxt1),
    ArgumentChoice::new("dxt1-alpha", ThmFormat::Dxt1Alpha),
    ArgumentChoice::new("dxt3", ThmFormat::Dxt3),
    ArgumentChoice::new("dxt5", ThmFormat::Dxt5),
    ArgumentChoice::new("rgba4444", ThmFormat::Rgba4444),
    ArgumentChoice::new("rgba1555", ThmFormat::Rgba1555),
    ArgumentChoice::new("rgb565", ThmFormat::Rgb565),
    ArgumentChoice::new("rgb", ThmFormat::Rgb),
    ArgumentChoice::new("rgba", ThmFormat::Rgba),
    ArgumentChoice::new("nvhs", ThmFormat::Nvhs),
    ArgumentChoice::new("nvhu", ThmFormat::Nvhu),
    ArgumentChoice::new("a8", ThmFormat::A8),
    ArgumentChoice::new("l8", ThmFormat::L8),
    ArgumentChoice::new("a8l8", ThmFormat::A8L8),
  ];

  /// Bump modes the SDK's editor offers.
  const BUMP_MODES: [ArgumentChoice<ThmBumpMode>; 3] = [
    ArgumentChoice::new("none", ThmBumpMode::None),
    ArgumentChoice::new("use", ThmBumpMode::Use),
    ArgumentChoice::new("use-parallax", ThmBumpMode::UseParallax),
  ];

  /// Shading pairs the SDK names.
  const MATERIALS: [ArgumentChoice<ThmMaterial>; 4] = [
    ArgumentChoice::new("oren-nayar-blin", ThmMaterial::OrenNayarBlin),
    ArgumentChoice::new("blin-phong", ThmMaterial::BlinPhong),
    ArgumentChoice::new("phong-metal", ThmMaterial::PhongMetal),
    ArgumentChoice::new("metal-oren-nayar", ThmMaterial::MetalOrenNayar),
  ];

  /// Declares every field flag on `command`, all optional, in the group [`Self::GROUP`].
  pub(crate) fn declare(command: Command) -> Command {
    command
      .arg(Self::choice(
        Self::TEXTURE_TYPE,
        "Texture type, which decides whether the engine uses the descriptor",
        &Self::TEXTURE_TYPES,
      ))
      .arg(Self::choice(
        Self::FORMAT,
        "Format the converter builds the texture in",
        &Self::FORMATS,
      ))
      .arg(
        Self::named(
          Self::MIP_FILTER,
          "Filter the converter uses to reduce each mip level. 'advanced' is the SDK's own chain",
        )
        .value_parser(
          PossibleValuesParser::new(ThmMipFilter::NAMED.map(|filter| filter.label().to_lowercase())).map(
            |name: String| {
              ThmMipFilter::NAMED
                .into_iter()
                .find(|filter| filter.label().eq_ignore_ascii_case(&name))
                .expect("Expected every possible value to name a filter")
            },
          ),
        ),
      )
      .arg(Self::choice(
        Self::BUMP_MODE,
        "Whether the renderer binds the bump pair",
        &Self::BUMP_MODES,
      ))
      .arg(Self::text(
        Self::BUMP_NAME,
        "Bump texture, as an engine path without extension, such as 'wpn\\wpn_pm\\wpn_pm_bump'",
      ))
      .arg(Self::text(
        Self::DETAIL_NAME,
        "Detail texture, as an engine path without extension. Empty for none",
      ))
      .arg(
        Self::named(
          Self::DETAIL_SCALE,
          "Number of times the detail texture repeats across the texture",
        )
        .value_parser(value_parser!(f32)),
      )
      .arg(Self::choice(
        Self::MATERIAL,
        "Shading pair the renderer blends between",
        &Self::MATERIALS,
      ))
      .arg(
        Self::named(
          Self::MATERIAL_WEIGHT,
          "Position of the texture between the two shadings of --material",
        )
        .value_parser(value_parser!(f32)),
      )
      .arg(Self::color(Self::BORDER_COLOR, "Border colour, as AARRGGBB in hex"))
      .arg(Self::color(
        Self::FADE_COLOR,
        "Colour the mip chain fades towards, as AARRGGBB in hex. Its alpha is the target of the alpha fade",
      ))
      .arg(
        Self::named(
          Self::FADE_AMOUNT,
          "How far each faded mip level moves towards the fade colour, in percent",
        )
        .value_parser(value_parser!(u32).range(0..=100)),
      )
      .arg(Self::named(Self::FADE_DELAY, "First mip level that fades").value_parser(value_parser!(u8)))
      .arg(Self::text(
        Self::EXT_NORMAL_MAP,
        "Normal map the bump generator uses instead of deriving one, as an engine path. Empty for none",
      ))
      .arg(
        Self::named(
          Self::VIRTUAL_HEIGHT,
          "Relief height for the bump generator. The game does not read it",
        )
        .value_parser(value_parser!(f32)),
      )
      .arg(Self::flags(
        Self::SET_FLAG,
        "Flags to set, by SDK name, comma-separated or repeated",
      ))
      .arg(Self::flags(
        Self::CLEAR_FLAG,
        "Flags to clear, by SDK name, comma-separated or repeated",
      ))
      .group(
        ArgGroup::new(Self::GROUP)
          .args([
            Self::TEXTURE_TYPE,
            Self::FORMAT,
            Self::MIP_FILTER,
            Self::BUMP_MODE,
            Self::BUMP_NAME,
            Self::DETAIL_NAME,
            Self::DETAIL_SCALE,
            Self::MATERIAL,
            Self::MATERIAL_WEIGHT,
            Self::BORDER_COLOR,
            Self::FADE_COLOR,
            Self::FADE_AMOUNT,
            Self::FADE_DELAY,
            Self::EXT_NORMAL_MAP,
            Self::VIRTUAL_HEIGHT,
            Self::SET_FLAG,
            Self::CLEAR_FLAG,
          ])
          .multiple(true),
      )
  }

  /// Reads the edit from the given field flags.
  ///
  /// # Errors
  ///
  /// Returns an error when one texture flag is both set and cleared.
  pub(crate) fn of(matches: &ArgMatches) -> XrfResult<ThmTextureEdit> {
    let set_flags: Vec<ThmTextureFlag> = Self::flags_of(matches, Self::SET_FLAG);
    let cleared_flags: Vec<ThmTextureFlag> = Self::flags_of(matches, Self::CLEAR_FLAG);

    if let Some(flag) = set_flags.iter().find(|flag| cleared_flags.contains(flag)) {
      return Err(XrfError::invalid(format!(
        "Flag '{}' is both set and cleared",
        flag.label()
      )));
    }

    Ok(ThmTextureEdit {
      texture_type: matches.get_one::<ThmTextureType>(Self::TEXTURE_TYPE).copied(),
      format: matches.get_one::<ThmFormat>(Self::FORMAT).copied(),
      mip_filter: matches.get_one::<ThmMipFilter>(Self::MIP_FILTER).copied(),
      bump_mode: matches.get_one::<ThmBumpMode>(Self::BUMP_MODE).copied(),
      bump_name: matches.get_one::<String>(Self::BUMP_NAME).cloned(),
      detail_name: matches.get_one::<String>(Self::DETAIL_NAME).cloned(),
      detail_scale: matches.get_one::<f32>(Self::DETAIL_SCALE).copied(),
      material: matches.get_one::<ThmMaterial>(Self::MATERIAL).copied(),
      material_weight: matches.get_one::<f32>(Self::MATERIAL_WEIGHT).copied(),
      border_color: matches.get_one::<u32>(Self::BORDER_COLOR).copied(),
      fade_color: matches.get_one::<u32>(Self::FADE_COLOR).copied(),
      fade_amount: matches.get_one::<u32>(Self::FADE_AMOUNT).copied(),
      fade_delay: matches.get_one::<u8>(Self::FADE_DELAY).copied(),
      ext_normal_map_name: matches.get_one::<String>(Self::EXT_NORMAL_MAP).cloned(),
      virtual_height: matches.get_one::<f32>(Self::VIRTUAL_HEIGHT).copied(),
      set_flags: Self::mask_of(&set_flags),
      cleared_flags: Self::mask_of(&cleared_flags),
      ..ThmTextureEdit::default()
    })
  }

  /// Returns the flag word with exactly `flags` set.
  fn mask_of(flags: &[ThmTextureFlag]) -> ThmTextureFlags {
    flags
      .iter()
      .fold(ThmTextureFlags::none(), |mask, flag| mask.with(*flag, true))
  }

  /// Creates a flag that takes one of the names in `table` and parses it into its value.
  fn choice<T: Copy + Send + Sync + 'static>(
    id: &'static str,
    help: &'static str,
    table: &'static [ArgumentChoice<T>],
  ) -> Arg {
    Self::named(id, help).value_parser(ArgumentChoice::parser(table))
  }

  /// Creates a flag whose long name is `id`.
  fn named(id: &'static str, help: &'static str) -> Arg {
    Arg::new(id).help(help).long(id)
  }

  fn text(id: &'static str, help: &'static str) -> Arg {
    Self::named(id, help).value_parser(value_parser!(String))
  }

  fn color(id: &'static str, help: &'static str) -> Arg {
    Self::named(id, help).value_parser(Self::parse_color)
  }

  fn flags(id: &'static str, help: &'static str) -> Arg {
    Self::named(id, help)
      .action(ArgAction::Append)
      .value_delimiter(',')
      .value_parser(
        PossibleValuesParser::new(ThmTextureFlag::NAMED.map(ThmTextureFlag::label)).map(|name: String| {
          ThmTextureFlag::NAMED
            .into_iter()
            .find(|flag| flag.label() == name)
            .expect("Expected every possible value to name a flag")
        }),
      )
  }

  fn flags_of(matches: &ArgMatches, id: &str) -> Vec<ThmTextureFlag> {
    matches
      .get_many::<ThmTextureFlag>(id)
      .map(|flags| flags.copied().collect())
      .unwrap_or_default()
  }

  /// Parses an `AARRGGBB` hex colour, with an optional `0x` or `#` prefix.
  fn parse_color(text: &str) -> Result<u32, String> {
    let digits: &str = text
      .strip_prefix("0x")
      .or_else(|| text.strip_prefix("0X"))
      .or_else(|| text.strip_prefix('#'))
      .unwrap_or(text);

    if digits.is_empty() || digits.len() > 8 {
      return Err(format!(
        "'{text}' is not a colour of at most eight hex digits, AARRGGBB"
      ));
    }

    u32::from_str_radix(digits, 16)
      .map_err(|_| format!("'{text}' is not a colour of at most eight hex digits, AARRGGBB"))
  }
}

#[cfg(test)]
mod tests {
  use xray_thm::{ThmBumpMode, ThmFormat, ThmMaterial, ThmTextureType};

  use super::ThmFieldArguments;

  #[test]
  fn names_every_member_the_sdk_names() {
    for format in ThmFormat::NAMED {
      assert!(
        ThmFieldArguments::FORMATS.iter().any(|choice| choice.value == format),
        "{format:?}"
      );
    }

    for texture_type in ThmTextureType::NAMED {
      assert!(
        ThmFieldArguments::TEXTURE_TYPES
          .iter()
          .any(|choice| choice.value == texture_type)
      );
    }

    for mode in ThmBumpMode::NAMED {
      assert!(ThmFieldArguments::BUMP_MODES.iter().any(|choice| choice.value == mode));
    }

    for material in ThmMaterial::NAMED {
      assert!(
        ThmFieldArguments::MATERIALS
          .iter()
          .any(|choice| choice.value == material)
      );
    }
  }

  #[test]
  fn reads_a_colour_in_hex_with_or_without_a_prefix() {
    assert_eq!(ThmFieldArguments::parse_color("7F7F7F7F"), Ok(0x7F7F_7F7F));
    assert_eq!(ThmFieldArguments::parse_color("0x00ff8000"), Ok(0x00FF_8000));
    assert_eq!(ThmFieldArguments::parse_color("#ff"), Ok(0xFF));
    assert!(ThmFieldArguments::parse_color("0x").is_err());
    assert!(ThmFieldArguments::parse_color("123456789").is_err());
    assert!(ThmFieldArguments::parse_color("red").is_err());
  }
}
