use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Arg, ArgMatches, Command};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_dds::{DdsMipFilter, Quality};

/// Encoder flags shared by `dds convert` and `dds make-bump`: `--mip-filter` and `--quality`.
pub(crate) struct DdsEncodeArguments;

impl DdsEncodeArguments {
  const MIP_FILTER: &'static str = "mip-filter";
  const QUALITY: &'static str = "quality";

  /// Default mip filter of a conversion.
  pub(crate) const CONVERT_MIP_FILTER: DdsMipFilter = DdsMipFilter::Kaiser;

  /// Default mip filter of a bump pair.
  ///
  /// The SDK's generator uses box: `DXTCompressBump` overrides only the flags, the type and the format of its
  /// `STextureParams`, whose constructor sets `kMIPFilterBox` (`xrDXT/NormalMapGen.cpp`,
  /// `editors/ECore/Editor/ETextureParams.h`).
  pub(crate) const BUMP_MIP_FILTER: DdsMipFilter = DdsMipFilter::Box;

  /// Quality levels of the encoder with their command-line names, cheapest first.
  const QUALITIES: [ArgumentChoice<Quality>; 3] = [
    ArgumentChoice::new("fast", Quality::Fast),
    ArgumentChoice::new("normal", Quality::Normal),
    ArgumentChoice::new("slow", Quality::Slow),
  ];

  /// Declares both flags on `command`, with `default_filter` as the default of `--mip-filter`.
  ///
  /// clap parses each value into its type, so an unknown name is a usage error.
  pub(crate) fn declare(command: Command, default_filter: DdsMipFilter) -> Command {
    command
      .arg(
        Arg::new(Self::MIP_FILTER)
          .help("Kernel the mip chain is reduced with, from the X-Ray converter's own family")
          .long(Self::MIP_FILTER)
          .default_value(default_filter.label().to_lowercase())
          .value_parser(
            PossibleValuesParser::new(Self::list_filter_names()).map(|name: String| {
              DdsMipFilter::from_label(&name).expect("Expected every possible value to name a filter of the family")
            }),
          ),
      )
      .arg(
        Arg::new(Self::QUALITY)
          .help("How hard the encoder works; `slow` costs seconds on BC7 and pennies on the rest")
          .long(Self::QUALITY)
          .default_value("slow")
          .value_parser(ArgumentChoice::parser(&Self::QUALITIES)),
      )
  }

  /// Returns the given mip filter, or the declared default.
  pub(crate) fn mip_filter_of(matches: &ArgMatches) -> DdsMipFilter {
    *matches
      .get_one::<DdsMipFilter>(Self::MIP_FILTER)
      .expect("Expected the mip filter to have a default")
  }

  /// Returns the given quality, or the default.
  pub(crate) fn quality_of(matches: &ArgMatches) -> Quality {
    *matches
      .get_one::<Quality>(Self::QUALITY)
      .expect("Expected the quality to have a default")
  }

  /// Lists the accepted filter names.
  fn list_filter_names() -> Vec<String> {
    DdsMipFilter::NAMED
      .iter()
      .map(|filter| filter.label().to_lowercase())
      .collect()
  }
}
