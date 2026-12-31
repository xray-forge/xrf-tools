use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, Section, read_engine_floats};
use xrf_session::{SessionPart, SessionParts, SessionSnapshot};
use xrf_text::XrayEncoding;
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::{LevelSource, SelectedLevel};
use crate::parts::{LevelMapArea, LevelMapDescription};
use crate::report::LevelReport;

/// Change event name of the map part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_MAP_PART: &str = "levelMap";

/// Map placement of a level, read from `level.ltx`.
pub struct LevelMapPart;

impl SessionPart for LevelMapPart {
  type Value = Option<LevelMapDescription>;

  const NAME: &'static str = LEVEL_MAP_PART;

  // One small config, read faster than a pool job starts.
  const IS_POOLED: bool = false;
}

impl LevelMapPart {
  /// Level config whose `[level_map]` places the map.
  pub(crate) const FILE: &'static str = "level.ltx";

  /// Section placing the map.
  const SECTION: &'static str = "level_map";

  /// Map corners as `r_fvector4` reads them: `min x, min z, max x, max z`.
  const BOUND_RECT_FIELD: &'static str = "bound_rect";

  const TEXTURE_FIELD: &'static str = "texture";

  /// Returns `parts` with `map` kept as the map part, read from `inputs` at open.
  pub(crate) fn with(parts: SessionParts, map: Option<LevelMapDescription>, inputs: XrayInputRecord) -> SessionParts {
    parts.with::<Self>(map, inputs)
  }

  /// Returns the open level's map, read on first request and kept; `None` when its config places none.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> Option<LevelMapDescription> {
    current
      .parts
      .get_or_record::<Self>(search, |search| Self::read(&current.source, search))
  }

  /// Reads the level map; `None` when the config is missing, places no map or is unreadable, which is logged.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch) -> Option<LevelMapDescription> {
    Self::read_checked(source, search)
      .inspect_err(|error| LevelReport::unreadable_map(source, error))
      .ok()
      .flatten()
  }

  /// Reads the map of a level that need not be open; `None` when its config is missing or places none.
  ///
  /// # Errors
  ///
  /// Returns an error when the config exists but cannot be read, or places a map that is not one.
  pub fn read_checked(source: &LevelSource, search: &XraySearch) -> XrfResult<Option<LevelMapDescription>> {
    let Some(bytes) = source.read_optional_file(search, Self::FILE)? else {
      return Ok(None);
    };

    XrayEncoding::WINDOWS_1251
      .decode(&bytes)
      .map_err(XrfError::from)
      .and_then(|text| Self::parse(&text))
      .map_err(|error| source.create_read_error(Self::FILE, &error))
  }

  /// Parses the map a level config places; `None` without `[level_map]`.
  ///
  /// # Errors
  ///
  /// Returns an error for invalid config text or a `bound_rect` that is not four numbers spanning an area.
  pub(crate) fn parse(text: &str) -> XrfResult<Option<LevelMapDescription>> {
    let ltx: Ltx = Ltx::read_from_str(text)?;
    let Some(section) = ltx.section(Self::SECTION) else {
      return Ok(None);
    };
    let [min_x, min_z, max_x, max_z]: [f32; 4] = Self::read_bound_rect(section)?;
    let area: LevelMapArea = LevelMapArea {
      min_x,
      min_z,
      max_x,
      max_z,
    };

    area
      .require_ground()
      .map_err(|error| XrfError::invalid(format!("[{}] {}: {error}", Self::SECTION, Self::BOUND_RECT_FIELD)))?;

    Ok(Some(LevelMapDescription {
      area,
      texture: section.get(Self::TEXTURE_FIELD).map(str::to_owned),
    }))
  }

  fn read_bound_rect(section: &Section) -> XrfResult<[f32; 4]> {
    let value: &str = section
      .get(Self::BOUND_RECT_FIELD)
      .ok_or_else(|| XrfError::invalid(format!("[{}] names no {}", Self::SECTION, Self::BOUND_RECT_FIELD)))?;

    <[f32; 4]>::try_from(read_engine_floats(value, 4)).map_err(|numbers| {
      XrfError::invalid(format!(
        "[{}] {} '{value}' reads as {} numbers, not four",
        Self::SECTION,
        Self::BOUND_RECT_FIELD,
        numbers.len()
      ))
    })
  }
}
