use xray_level::LevelAiFile;
use xrf_error::XrfResult;
use xrf_level_source::{LevelSource, SelectedLevel};
use xrf_renderer_contract::RenderLevelAiMap;
use xrf_renderer_xray_import::XrayAiMapImport;
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

/// Change event name of the AI map part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_AI_MAP_PART: &str = "aiMap";

/// Session part recording the inputs of a level's AI map, `level.ai`; the renderer holds the map.
pub struct LevelAiMapPart;

impl SessionPart for LevelAiMapPart {
  type Value = ();

  const NAME: &'static str = LEVEL_AI_MAP_PART;

  const IS_POOLED: bool = false;
}

impl LevelAiMapPart {
  /// Reads the open level's AI map for the renderer, recording its inputs; `None` when the level has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the map cannot be read.
  pub(crate) fn read(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
  ) -> XrfResult<Option<RenderLevelAiMap>> {
    current
      .parts
      .record_read::<Self, _>(search, |search| Self::read_recorded(&current.source, search))
  }

  fn read_recorded(source: &LevelSource, search: &XraySearch) -> XrfResult<Option<RenderLevelAiMap>> {
    let Some(bytes) = source.read_optional_file(search, LevelAiFile::FILE_NAME)? else {
      return Ok(None);
    };
    let (file, nodes) = LevelAiFile::read_with_nodes_from_bytes(bytes)
      .map_err(|error| source.create_read_error(LevelAiFile::FILE_NAME, &error))?;

    Ok(Some(XrayAiMapImport::import(&file.header, &nodes)))
  }
}
