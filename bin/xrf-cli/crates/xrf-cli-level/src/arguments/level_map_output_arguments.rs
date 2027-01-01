use std::path::{Path, PathBuf};

use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_level_map_renderer::{LevelMapDdsSettings, LevelMapFormat};
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};

/// Flags of a map's file: its directory, its format and the colour under what no geometry covers.
pub(crate) struct LevelMapOutputArguments;

impl LevelMapOutputArguments {
  const DEST: &'static str = "dest";
  const FORMAT: &'static str = "format";
  const BACKDROP: &'static str = "backdrop";

  const FORMATS: [ArgumentChoice<LevelMapFormat>; 3] = [
    ArgumentChoice::new("png", LevelMapFormat::Png),
    ArgumentChoice::explained(
      "dds",
      LevelMapFormat::Dds(LevelMapDdsSettings {
        format: TextureEncodingFormat::Bc7,
        quality: TextureEncodingQuality::Slow,
        is_mipmapped: true,
      }),
      "A BC7 texture with mipmaps, each side rounded to a multiple of four pixels",
    ),
    ArgumentChoice::explained(
      "tga",
      LevelMapFormat::Tga,
      "Uncompressed, as the game's own level map command writes",
    ),
  ];

  pub(crate) fn declare(command: Command) -> Command {
    command
      .arg(
        Arg::new(Self::DEST)
          .help("Directory to write each map to, under the name of the level's own map, such as map_zaton")
          .short('d')
          .long(Self::DEST)
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new(Self::FORMAT)
          .help("Format of the maps, and the extension of their files")
          .long(Self::FORMAT)
          .default_value(Self::FORMATS[0].name)
          .value_parser(ArgumentChoice::parser(&Self::FORMATS)),
      )
      .arg(
        Arg::new(Self::BACKDROP)
          .help("Colour to put where the level has nothing, as RRGGBB in hex. Transparent by default")
          .long(Self::BACKDROP)
          .value_name("RRGGBB")
          .value_parser(Self::parse_color),
      )
  }

  pub(crate) fn get_directory(matches: &ArgMatches) -> &Path {
    matches.get_one::<PathBuf>(Self::DEST).expect("Expected a destination")
  }

  pub(crate) fn get_format(matches: &ArgMatches) -> LevelMapFormat {
    *matches
      .get_one::<LevelMapFormat>(Self::FORMAT)
      .expect("Expected the format to default")
  }

  /// Returns the backdrop as red, green and blue; `None` to keep the map transparent.
  pub(crate) fn get_backdrop(matches: &ArgMatches) -> Option<[u8; 3]> {
    matches.get_one::<[u8; 3]>(Self::BACKDROP).copied()
  }

  fn parse_color(text: &str) -> Result<[u8; 3], String> {
    let digits: &str = text.strip_prefix('#').unwrap_or(text);

    if digits.len() != 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
      return Err(format!("expected six hex digits, such as 20262b, not '{text}'"));
    }

    let [_, red, green, blue]: [u8; 4] = u32::from_str_radix(digits, 16)
      .map_err(|error| error.to_string())?
      .to_be_bytes();

    Ok([red, green, blue])
  }
}
