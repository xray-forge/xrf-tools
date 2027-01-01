use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_error::{XrfError, XrfResult};
use xrf_level_map_renderer::{
  LEVEL_MAP_DEFAULT_LONG_SIDE, LEVEL_MAP_DEFAULT_SETTLE_FRAMES, LevelMapRequest, LevelMapSupersampling, LevelMapVolume,
};
use xrf_level_source::LevelMapArea;
use xrf_renderer_contract::RENDER_MAP_MOST_PIXELS;

use crate::arguments::LevelMapLookArguments;

/// Flags of a map's area, heights, size and quality.
pub(crate) struct LevelMapRequestArguments;

/// Part of a level whose area a map takes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum AreaSource {
  LevelMap,
  LevelGeometry,
}

impl LevelMapRequestArguments {
  const AREA: &'static str = "area";
  const RECT: &'static str = "rect";
  const BOTTOM: &'static str = "bottom";
  const TOP: &'static str = "top";
  const SIZE: &'static str = "size";
  const PIXELS_PER_METRE: &'static str = "pixels-per-metre";
  const SUPERSAMPLING: &'static str = "supersampling";
  const SETTLE_FRAMES: &'static str = "settle-frames";

  /// Most frames drawn at a tile, far past what any picture needs to settle.
  const MOST_SETTLE_FRAMES: i64 = 1024;

  const AREAS: [ArgumentChoice<AreaSource>; 2] = [
    ArgumentChoice::explained(
      "level-map",
      AreaSource::LevelMap,
      "The area of the game's own map, 'bound_rect' in the level's level.ltx",
    ),
    ArgumentChoice::explained(
      "level-geometry",
      AreaSource::LevelGeometry,
      "Everything the level has, up to its farthest hill",
    ),
  ];

  const SUPERSAMPLINGS: [ArgumentChoice<u32>; 3] = [
    ArgumentChoice::new("1", 1),
    ArgumentChoice::new("2", 2),
    ArgumentChoice::new("4", 4),
  ];

  pub(crate) fn declare(command: Command) -> Command {
    command
      .arg(
        Arg::new(Self::AREA)
          .help("Part of the level to draw. By default the area of its own map, or everything when it has none")
          .long(Self::AREA)
          .value_parser(ArgumentChoice::parser(&Self::AREAS)),
      )
      .arg(
        Arg::new(Self::RECT)
          .help("Corners of the area in metres, in place of --area")
          .long(Self::RECT)
          .value_name("MIN_X,MIN_Z,MAX_X,MAX_Z")
          .allow_hyphen_values(true)
          .conflicts_with(Self::AREA)
          .value_parser(Self::parse_rect),
      )
      .arg(Self::create_height(
        Self::BOTTOM,
        "Lowest height to draw, in metres. By default the level's lowest point",
      ))
      .arg(Self::create_height(
        Self::TOP,
        "Highest height to draw, in metres: a lower one opens the floors beneath it. By default the level's highest \
         point",
      ))
      .arg(
        Arg::new(Self::SIZE)
          .help(format!(
            "Pixels of the map's longer side, up to {RENDER_MAP_MOST_PIXELS}; the other follows the area's shape"
          ))
          .long(Self::SIZE)
          .default_value(LEVEL_MAP_DEFAULT_LONG_SIDE.to_string())
          .value_parser(value_parser!(u32).range(1..=i64::from(RENDER_MAP_MOST_PIXELS))),
      )
      .arg(
        Arg::new(Self::PIXELS_PER_METRE)
          .help("Pixels of a metre, in place of --size, so that levels of any size are drawn at one scale")
          .long(Self::PIXELS_PER_METRE)
          .conflicts_with(Self::SIZE)
          .value_parser(Self::parse_scale),
      )
      .arg(
        Arg::new(Self::SUPERSAMPLING)
          .help(
            "Times each side is drawn larger and then reduced, for smoother edges. By default 2 up to 4096 pixels, \
             else 1. 4 needs a map of at most 1920 pixels",
          )
          .long(Self::SUPERSAMPLING)
          .value_parser(ArgumentChoice::parser(&Self::SUPERSAMPLINGS)),
      )
      .arg(
        Arg::new(Self::SETTLE_FRAMES)
          .help("Frames drawn at each tile before the one that is kept, for effects that build up over frames")
          .long(Self::SETTLE_FRAMES)
          .default_value(LEVEL_MAP_DEFAULT_SETTLE_FRAMES.to_string())
          .value_parser(value_parser!(u32).range(1..=Self::MOST_SETTLE_FRAMES)),
      )
  }

  /// Refuses a size, supersampling or heights that no level has a map of. A scale gives a size only with an area,
  /// so [`Self::check_area`] checks that.
  ///
  /// # Errors
  ///
  /// Returns an error when the supersampling is past the limit of the size, or `--top` is not above `--bottom`.
  pub(crate) fn check(matches: &ArgMatches) -> XrfResult {
    if !matches.contains_id(Self::PIXELS_PER_METRE) {
      LevelMapSupersampling::of_size(Self::get_size(matches)).resolve(Self::get_supersampling(matches))?;
    }

    if let (Some(bottom), Some(top)) = (matches.get_one::<f32>(Self::BOTTOM), matches.get_one::<f32>(Self::TOP))
      && bottom >= top
    {
      return Err(XrfError::invalid(format!("--top {top} is not above --bottom {bottom}")));
    }

    Ok(())
  }

  /// Refuses a map of `area` in `level` whose size or supersampling is past its limit.
  ///
  /// # Errors
  ///
  /// Returns an error that names the level.
  pub(crate) fn check_area(matches: &ArgMatches, level: &str, area: &LevelMapArea) -> XrfResult {
    LevelMapSupersampling::of_size(Self::get_long_side(matches, area))
      .resolve(Self::get_supersampling(matches))
      .map(|_| ())
      .map_err(|error| XrfError::invalid(format!("Level {level} has no such map: {error}")))
  }

  /// Returns the area to draw of `level`, whose own map covers `placed`; `None` for the whole geometry.
  ///
  /// # Errors
  ///
  /// Returns an error when `--area level-map` is given and the level places no map.
  pub(crate) fn choose_area(
    matches: &ArgMatches,
    level: &str,
    placed: Option<LevelMapArea>,
  ) -> XrfResult<Option<LevelMapArea>> {
    match (
      matches.get_one::<LevelMapArea>(Self::RECT),
      matches.get_one::<AreaSource>(Self::AREA),
    ) {
      (Some(rect), _) => Ok(Some(*rect)),
      (None, Some(AreaSource::LevelGeometry)) => Ok(None),
      (None, Some(AreaSource::LevelMap)) => placed.map(Some).ok_or_else(|| {
        XrfError::invalid(format!(
          "The level.ltx of {level} places no map, so its area is --area level-geometry or a --rect"
        ))
      }),
      (None, None) => Ok(placed),
    }
  }

  /// Returns the request for a map of `area`, else of the whole `volume` of the level.
  pub(crate) fn of(matches: &ArgMatches, area: Option<LevelMapArea>, volume: &LevelMapVolume) -> LevelMapRequest {
    let area: LevelMapArea = area.unwrap_or(volume.area);

    LevelMapRequest {
      area,
      bottom: matches.get_one::<f32>(Self::BOTTOM).copied().unwrap_or(volume.bottom),
      top: matches.get_one::<f32>(Self::TOP).copied().unwrap_or(volume.top),
      long_side: Self::get_long_side(matches, &area),
      supersampling: Self::get_supersampling(matches),
      settle_frames: *matches
        .get_one::<u32>(Self::SETTLE_FRAMES)
        .expect("Expected the settle frames"),
      is_grassed: LevelMapLookArguments::is_grassed(matches),
    }
  }

  /// Returns the pixels of the longer side of a map of `area`: the size asked for, or the area's at the scale.
  fn get_long_side(matches: &ArgMatches, area: &LevelMapArea) -> u32 {
    let Some(scale) = matches.get_one::<f64>(Self::PIXELS_PER_METRE) else {
      return Self::get_size(matches);
    };
    let width: f64 = f64::from(area.max_x) - f64::from(area.min_x);
    let height: f64 = f64::from(area.max_z) - f64::from(area.min_z);

    ((width.max(height) * scale).round() as u32).max(1)
  }

  fn get_size(matches: &ArgMatches) -> u32 {
    *matches.get_one::<u32>(Self::SIZE).expect("Expected a size")
  }

  fn get_supersampling(matches: &ArgMatches) -> Option<u32> {
    matches.get_one::<u32>(Self::SUPERSAMPLING).copied()
  }

  fn create_height(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
      .help(help)
      .long(name)
      .allow_negative_numbers(true)
      .value_parser(Self::parse_metres)
  }

  fn parse_metres(text: &str) -> Result<f32, String> {
    text
      .trim()
      .parse::<f32>()
      .ok()
      .filter(|metres| metres.is_finite())
      .ok_or_else(|| format!("expected a number of metres, not '{text}'"))
  }

  fn parse_scale(text: &str) -> Result<f64, String> {
    text
      .trim()
      .parse::<f64>()
      .ok()
      .filter(|scale| scale.is_finite() && *scale > 0.0)
      .ok_or_else(|| format!("expected a number of pixels above zero, not '{text}'"))
  }

  fn parse_rect(text: &str) -> Result<LevelMapArea, String> {
    let corners: Vec<f32> = text.split(',').map(Self::parse_metres).collect::<Result<_, _>>()?;
    let [min_x, min_z, max_x, max_z]: [f32; 4] = corners
      .try_into()
      .map_err(|corners: Vec<f32>| format!("expected four numbers, not {}", corners.len()))?;
    let area: LevelMapArea = LevelMapArea {
      min_x,
      min_z,
      max_x,
      max_z,
    };

    area.require_ground().map_err(|error| error.to_string())?;

    Ok(area)
  }
}
