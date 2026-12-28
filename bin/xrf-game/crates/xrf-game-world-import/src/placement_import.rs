use xray_spawn::{AlifeObject, AlifeObjectAbstract, SpawnId, SpawnPacketHeader, SpawnPlacedObject, SpawnPlacedObjects};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigFile;
use xrf_game_graph::{GraphLevel, GraphVertexId, LevelId, WorldGraph};
use xrf_game_objects::{ObjectSwitching, Placement, PlacementKey, Placements, StoryId};
use xrf_game_state::{PlacementParts, StoryObject};
use xrf_math::glam::Vec3;

use crate::object_rows_import::ObjectRowsImport;
use crate::part_import::PartImport;

/// Reader of a spawn's placed objects into placements.
pub(crate) struct PlacementImport;

impl PlacementImport {
  /// Most skipped objects to log one by one.
  const LOGGED_SKIPS: usize = 5;

  /// Creates the placements of the objects in `placed` over `graph`, in the file's order, and their parts. Objects that
  /// did not read are logged and left out.
  ///
  /// # Errors
  ///
  /// Returns an error for an object without a name, two that share a key or a story id, or a level that `graph` lacks.
  pub(crate) fn create_placements(
    placed: SpawnPlacedObjects,
    graph: &WorldGraph,
  ) -> XrfResult<(Placements, PlacementParts)> {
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
    let mut parts: PlacementParts = PlacementParts::default();

    for (key, level, object) in placed {
      PartImport::add_parts(&mut parts, &key, &object);
      placements.add(Self::create_placement(
        key,
        level,
        Self::find_holder(&keys, &object),
        &object,
      ))?;
    }

    Ok((placements, parts))
  }

  /// Creates the placement of `object` under `key`, held by `holder`.
  ///
  /// An object without X-Ray's abstract part, such as a graph point, stands on no vertex, never switches and has no
  /// custom data.
  fn create_placement(
    key: PlacementKey,
    level: Option<LevelId>,
    holder: Option<PlacementKey>,
    object: &AlifeObject,
  ) -> Placement {
    let header: &SpawnPacketHeader = &object.header;
    let placed: Option<&AlifeObjectAbstract> = object.inherited.get_abstract();

    Placement {
      key,
      level,
      story_id: Self::read_story_id(object),
      holder,
      section: header.section.clone(),
      name: header.name.clone(),
      class: object.clsid.clone(),
      position: Vec3::new(header.position.x, header.position.y, header.position.z),
      direction: Vec3::new(header.direction.x, header.direction.y, header.direction.z),
      game_vertex: placed
        .and_then(AlifeObjectAbstract::get_game_vertex_id)
        .map(|id| GraphVertexId::of_index(id.0)),
      switching: placed.map_or(ObjectSwitching::Never, |placed| {
        ObjectSwitching::of_class(object.inherited.get_class(), placed.flags)
      }),
      custom_data: placed.map(|placed| placed.custom_data.clone()),
      rows: ObjectRowsImport::read_rows(&object.inherited),
    }
  }

  fn find_level<'a>(levels: &HashMap<u8, &'a GraphLevel>, id: u8, object: &AlifeObject) -> XrfResult<&'a GraphLevel> {
    levels.get(&id).copied().ok_or_else(|| {
      XrfError::invalid(format!(
        "Placed object '{}' stands on level {id}, which the world graph lacks",
        object.header.name
      ))
    })
  }

  /// Returns the key of the object that holds `object`, among the `keys` by spawn id. A holder that did not read or is
  /// not in the file is logged, and leaves the object held by nothing.
  fn find_holder(keys: &HashMap<SpawnId, PlacementKey>, object: &AlifeObject) -> Option<PlacementKey> {
    if !object.header.has_parent() {
      return None;
    }

    let holder: Option<&PlacementKey> = keys.get(&SpawnId(u32::from(object.header.parent_id)));

    if holder.is_none() {
      log::warn!(
        "Placed object '{}' is held by nothing, as the spawn has no object {} to hold it",
        object.header.name,
        object.header.parent_id
      );
    }

    holder.cloned()
  }

  /// Returns the story id in the custom data of `object`. Custom data that does not parse is logged, and gives none.
  fn read_story_id(object: &AlifeObject) -> Option<StoryId> {
    // Most objects have no such section, and parsing all of them would slow the start of a game.
    let text: &String = object
      .inherited
      .get_custom_data()
      .filter(|text| text.contains(StoryObject::SECTION))?;

    match ConfigFile::parse(&object.header.name, text) {
      Ok(config) => StoryObject::read_story_id(&config),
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
