use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, Section, read_engine_floats};
use xrf_session::{SessionPart, SessionParts, SessionSnapshot};
use xrf_utils::{decode_bytes_to_string, new_windows1251_encoder};
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::{LevelSource, SelectedLevel};
use crate::parts::{LevelMapArea, LevelMapDescription};
use crate::report::LevelReport;

/// Change event name of the map part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_MAP_PART: &str = "levelMap";

/// Level map placement, read from `level.ltx` alone, so config edits update only this part.
pub struct LevelMapPart;

impl SessionPart for LevelMapPart {
  type Value = Option<LevelMapDescription>;

  const NAME: &'static str = LEVEL_MAP_PART;

  // Read from one small config, which a thread of its own would only delay.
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
    let bytes: Vec<u8> = source
      .read_optional_file(search, Self::FILE)
      .inspect_err(|error| LevelReport::unreadable_map(source, error))
      .ok()
      .flatten()?;

    decode_bytes_to_string(&bytes, new_windows1251_encoder())
      .map_err(XrfError::from)
      .and_then(|text| Self::parse(&text))
      .inspect_err(|error| LevelReport::unreadable_map(source, &source.create_read_error(Self::FILE, error)))
      .ok()
      .flatten()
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

    area.require_ground().map_err(|error| {
      XrfError::new_invalid_error(format!("[{}] {}: {error}", Self::SECTION, Self::BOUND_RECT_FIELD))
    })?;

    Ok(Some(LevelMapDescription {
      area,
      texture: section.get(Self::TEXTURE_FIELD).map(str::to_owned),
    }))
  }

  fn read_bound_rect(section: &Section) -> XrfResult<[f32; 4]> {
    let value: &str = section
      .get(Self::BOUND_RECT_FIELD)
      .ok_or_else(|| XrfError::new_invalid_error(format!("[{}] names no {}", Self::SECTION, Self::BOUND_RECT_FIELD)))?;

    <[f32; 4]>::try_from(read_engine_floats(value, 4)).map_err(|numbers| {
      XrfError::new_invalid_error(format!(
        "[{}] {} '{value}' reads as {} numbers, not four",
        Self::SECTION,
        Self::BOUND_RECT_FIELD,
        numbers.len()
      ))
    })
  }
}
