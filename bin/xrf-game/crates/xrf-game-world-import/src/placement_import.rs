use xray_spawn::{AlifeObject, SpawnId, SpawnPlacedObject, SpawnPlacedObjects};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigFile;
use xrf_game_graph::{GraphLevel, LevelId, WorldGraph};
use xrf_game_objects::{Placement, PlacementKey, Placements, StoryId};

/// Reader of a spawn's placed objects into placements.
pub(crate) struct PlacementImport;

impl PlacementImport {
  /// Section of an object's custom data that names the object for scripts.
  const STORY_SECTION: &'static str = "story_object";

  /// Key of the name in [`Self::STORY_SECTION`].
  const STORY_KEY: &'static str = "story_id";

  /// Most skipped objects to log one by one.
  const LOGGED_SKIPS: usize = 5;

  /// Creates the placements of the objects in `placed` over `graph`, in the file's order. Objects that did not read are
  /// logged and left out.
  ///
  /// # Errors
  ///
  /// Returns an error for an object without a name, two that share a key or a story id, or a level that `graph` lacks.
  pub(crate) fn create_placements(placed: SpawnPlacedObjects, graph: &WorldGraph) -> XrfResult<Placements> {
    let SpawnPlacedObjects {
      levels,
      objects,
      total,
      skipped,
    } = placed;

    if !skipped.is_empty() {
      log::warn!("{} of the spawn's {total} objects do not read", skipped.len());
    }

    for skipped in skipped.iter().take(Self::LOGGED_SKIPS) {
      log::warn!("Spawn object {} skipped: {}", skipped.index, skipped.reason);
    }

    let levels: HashMap<u8, &GraphLevel> = levels
      .iter()
      .filter_map(|level| Some((level.id, graph.find_level(&level.name)?)))
      .collect();
    let placed: Vec<(PlacementKey, Option<LevelId>, AlifeObject)> = objects
      .into_iter()
      .map(|SpawnPlacedObject { object, level }| {
        let level: Option<&GraphLevel> = level.map(|id| Self::find_level(&levels, id, &object)).transpose()?;

        Ok((
          PlacementKey::new(level.map(|level| level.name.as_str()), &object.header.name)?,
          level.map(|level| level.id),
          object,
        ))
      })
      .collect::<XrfResult<_>>()?;
    let keys: HashMap<SpawnId, PlacementKey> = placed
      .iter()
      .map(|(key, _, object)| (object.header.spawn_id, key.clone()))
      .collect();
    let mut placements: Placements = Placements::default();

    for (key, level, object) in placed {
      placements.add(Placement {
        key,
        level,
        story_id: Self::read_story_id(&object),
        holder: object
          .header
          .has_parent()
          .then(|| keys.get(&SpawnId(u32::from(object.header.parent_id))).cloned())
          .flatten(),
        object,
      })?;
    }

    Ok(placements)
  }

  fn find_level<'a>(levels: &HashMap<u8, &'a GraphLevel>, id: u8, object: &AlifeObject) -> XrfResult<&'a GraphLevel> {
    levels.get(&id).copied().ok_or_else(|| {
      XrfError::invalid(format!(
        "Placed object '{}' stands on level {id}, which the world graph lacks",
        object.header.name
      ))
    })
  }

  /// Returns the story id in the custom data of `object`. Custom data that does not parse is logged, and gives none.
  fn read_story_id(object: &AlifeObject) -> Option<StoryId> {
    // Most objects have no such section, and parsing all of them would slow the start of a game.
    let text: &String = object
      .inherited
      .get_custom_data()
      .filter(|text| text.contains(Self::STORY_SECTION))?;

    match ConfigFile::parse(&object.header.name, text) {
      Ok(config) => config
        .get_ltx()
        .section(Self::STORY_SECTION)?
        .get(Self::STORY_KEY)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(StoryId::new),
      Err(error) => {
        log::warn!(
          "Placed object '{}' gets no story id, as its custom data does not parse: {error}",
          object.header.name
        );

        None
      }
    }
  }
}
