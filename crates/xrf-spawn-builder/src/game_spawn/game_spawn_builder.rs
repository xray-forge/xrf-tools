use std::time::{Duration, Instant};

use uuid::Uuid;
use xrf_chunk::FormatWidth;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_hash::ContentGuid;
use xrf_report::Report;
use xrf_spawn::{
  AlifeBuiltFields, AlifeObject, ArtefactSpawnPoint, Patrol, SpawnALifeSpawnsChunk, SpawnArtefactSpawnsChunk,
  SpawnFile, SpawnGraphsChunk, SpawnHeaderChunk, SpawnPatrolsChunk,
};

use crate::entity::spawn_level_changer_links::SpawnLevelChangerLinks;
use crate::entity::spawn_level_entities::SpawnLevelEntities;
use crate::entity::spawn_level_vertices::SpawnLevelVertices;
use crate::entity::spawn_patrols::SpawnPatrols;
use crate::game_spawn::game_spawn_build::GameSpawnBuild;
use crate::game_spawn::game_spawn_level::GameSpawnLevel;
use crate::game_spawn::game_spawn_options::GameSpawnOptions;
use crate::game_spawn::game_spawn_report::GameSpawnReport;
use crate::game_spawn::spawn_actor_start::SpawnActorStart;
use crate::merge::spawn_game_graph_merge::SpawnGameGraphMerge;
use crate::merge::spawn_game_graph_merger::SpawnGameGraphMerger;
use crate::merge::spawn_merge_level::SpawnMergeLevel;
use crate::merge::spawn_random::SpawnRandom;
use crate::separator::spawn_separator_check::SpawnSeparatorCheck;
use crate::separator::spawn_separator_cut::SpawnSeparatorCut;

/// Builds a game spawn from its levels, `CGameSpawnConstructor`.
///
/// Merges the levels' game graphs, places entities and patrols level by level in id order, then links level changers,
/// lays out artefact points and places the actor. One random stream runs through all levels.
///
/// The output is deterministic, unlike xrAI's: patrols are sorted by name, patrol points over no node take a vertex of
/// their level, and GUIDs derive from content. Cases xrAI asserts on are errors, and cases it tolerates are reported.
pub struct GameSpawnBuilder;

impl GameSpawnBuilder {
  /// Version of the spawn, `XRAI_CURRENT_VERSION`.
  pub const VERSION: u32 = 10;

  /// Builds the game spawn of `levels` with `options`.
  ///
  /// # Errors
  ///
  /// Returns an error when the levels do not merge ([`SpawnGameGraphMerger::merge`]), a level has no graph point or
  /// entity, a story id or patrol name repeats, a level changer cannot be linked, the levels hold no actor or several,
  /// the start level is not built, or a restrictor cuts an AI map with [`GameSpawnOptions::is_separator_strict`] set.
  pub fn build(levels: &[GameSpawnLevel<'_>], options: &GameSpawnOptions) -> XrfResult<GameSpawnBuild> {
    let mut ordered: Vec<&GameSpawnLevel<'_>> = levels.iter().collect();

    ordered.sort_by_key(|level| level.merge.id);
    Self::ensure_graph_points(&ordered)?;

    let merges: Vec<SpawnMergeLevel<'_>> = ordered.iter().map(|level| level.merge.clone()).collect();
    let mut random: SpawnRandom = SpawnRandom::new();
    let merge: SpawnGameGraphMerge = SpawnGameGraphMerger::merge(&merges, &mut random)?;
    let mut entities: Vec<SpawnLevelEntities> = Vec::new();
    let mut patrols: Vec<Patrol> = Vec::new();
    let mut cuts: Vec<SpawnSeparatorCut> = Vec::new();
    let mut separators_took: Duration = Duration::ZERO;
    let mut first: u16 = 0;

    for (level, merge_level) in ordered.iter().zip(&merges) {
      // Every level keeps a graph point, so `first` is always a vertex of the merged graph.
      let vertices: SpawnLevelVertices = SpawnLevelVertices {
        first,
        first_node: merge.graph.vertices[usize::from(first)].level_vertex_id,
      };

      let level_entities: SpawnLevelEntities = SpawnLevelEntities::build(level, &vertices, &mut random)?;
      let started: Instant = Instant::now();

      cuts.extend(SpawnSeparatorCheck::new(merge_level.map).find_cuts(&merge_level.name, &level_entities.objects));
      separators_took += started.elapsed();
      entities.push(level_entities);

      if let Some(game) = level.game {
        patrols.extend(SpawnPatrols::build(merge_level, game, &vertices));
      }

      first = u16::narrow(usize::from(first) + merge_level.points.len(), "A game vertex id")?;
    }

    Self::ensure_story_ids(&merges, &entities)?;
    Self::ensure_separators(&cuts, options)?;
    SpawnLevelChangerLinks::fill(&merges, &mut entities, &merge.graph)?;
    Self::sort_patrols(&mut patrols)?;

    let mut spawn: SpawnFile = SpawnFile {
      header: SpawnHeaderChunk {
        version: Self::VERSION,
        guid: Uuid::nil(),
        graph_guid: merge.graph.header.guid,
        objects_count: 0,
        levels_count: u32::narrow(merges.len(), "A spawn's level count")?,
      },
      alife_spawn: SpawnALifeSpawnsChunk { objects: Vec::new() },
      artefact_spawn: SpawnArtefactSpawnsChunk { nodes: Vec::new() },
      patrols: SpawnPatrolsChunk { patrols },
      graphs: merge.graph,
    };

    Self::lay_out(entities, &mut spawn)?;
    Self::place_actor(&mut spawn, options.start.as_deref())?;
    spawn.header.guid = Self::derive_guid(&spawn)?;

    Ok(GameSpawnBuild {
      spawn,
      report: Report::new(vec![
        GameSpawnReport::get_graph_points(&ordered),
        GameSpawnReport::get_connections(&merge.skipped),
        GameSpawnReport::get_separators(&cuts, separators_took),
      ]),
    })
  }

  /// Refuses a level left without graph points, naming why each was removed. Runs before the merge, which would fail on
  /// the empty cross table.
  fn ensure_graph_points(levels: &[&GameSpawnLevel<'_>]) -> XrfResult {
    let Some(level) = levels.iter().find(|level| level.merge.points.is_empty()) else {
      return Ok(());
    };

    let removed: Vec<String> = level
      .removed
      .iter()
      .map(|point| format!("{}, {}", point.name, point.removal))
      .collect();

    Err(XrfError::invalid(if removed.is_empty() {
      format!(
        "Level {} has no graph point, so no game vertex its entities can stand on",
        level.merge.name
      )
    } else {
      format!(
        "Level {} keeps no graph point, so no game vertex its entities can stand on; left out: {}",
        level.merge.name,
        removed.join("; ")
      )
    }))
  }

  /// Refuses a story id used by two entities of the build (`add_story_object`).
  fn ensure_story_ids(levels: &[SpawnMergeLevel<'_>], entities: &[SpawnLevelEntities]) -> XrfResult {
    let mut owners: BTreeMap<u32, String> = BTreeMap::new();

    for (level, level_entities) in levels.iter().zip(entities) {
      for object in &level_entities.objects {
        let Some(story_id) = object.inherited.get_abstract().and_then(|base| base.get_story_id()) else {
          continue;
        };

        let owner: String = format!("{} on level {}", object.header.name, level.name);

        if let Some(other) = owners.insert(story_id, owner.clone()) {
          return Err(XrfError::invalid(format!(
            "Story id {story_id} names both {other} and {owner}"
          )));
        }
      }
    }

    Ok(())
  }

  /// Refuses separator cuts when the options ask for it.
  fn ensure_separators(cuts: &[SpawnSeparatorCut], options: &GameSpawnOptions) -> XrfResult {
    match cuts.first().filter(|_| options.is_separator_strict) {
      Some(cut) => Err(XrfError::invalid(format!(
        "Restrictors cut an AI map apart, {} in all; on level {}: {}",
        cuts.len(),
        cut.level,
        cut.describe()
      ))),
      None => Ok(()),
    }
  }

  /// Lays out the levels' objects in order, each numbered by its index (`add_object`), and the zones' artefact points,
  /// with each zone's offset (`update_artefact_spawn_positions`).
  fn lay_out(entities: Vec<SpawnLevelEntities>, spawn: &mut SpawnFile) -> XrfResult {
    let objects: &mut Vec<AlifeObject> = &mut spawn.alife_spawn.objects;
    let artefacts: &mut Vec<ArtefactSpawnPoint> = &mut spawn.artefact_spawn.nodes;

    for level in entities {
      for (mut object, points) in level.objects.into_iter().zip(level.artefacts) {
        let mut fields: AlifeBuiltFields = object.get_built_fields();

        fields.spawn_id = u16::try_from(objects.len())
          .map_err(|_| XrfError::invalid("The levels hold more objects than a spawn numbers"))?;

        if let Some(points) = points {
          fields.artefact_position_offset = Some(u32::narrow(artefacts.len(), "An artefact point offset")?);
          artefacts.extend(points);
        }

        object.set_built_fields(&fields);
        objects.push(object);
      }
    }

    spawn.header.objects_count = u32::narrow(objects.len(), "A spawn's object count")?;

    Ok(())
  }

  /// Checks that the build holds one actor and moves it when `start` names another level (`process_actor`), through
  /// [`SpawnActorStart::find_vertex`].
  fn place_actor(spawn: &mut SpawnFile, start: Option<&str>) -> XrfResult {
    let graph: &SpawnGraphsChunk = &spawn.graphs;
    let mut actors = spawn
      .alife_spawn
      .objects
      .iter_mut()
      .filter(|object| SpawnLevelEntities::is_actor(object));
    let actor: &mut AlifeObject = actors
      .next()
      .ok_or_else(|| XrfError::invalid("The levels hold no actor"))?;

    if let Some(other) = actors.next() {
      return Err(XrfError::invalid(format!(
        "The levels hold more than one actor: {} and {}",
        actor.header.name, other.header.name
      )));
    }

    let Some(start) = start else {
      return Ok(());
    };
    let Some(level) = graph.levels.iter().find(|level| level.name == start) else {
      return Err(XrfError::invalid(format!(
        "The start level {start} is not a level of the build"
      )));
    };
    let mut fields = actor.get_built_fields();
    let Some(from) = fields.game_vertex_id else {
      return Ok(());
    };

    if graph.vertices[usize::from(from)].level_id == level.id {
      return Ok(());
    }

    let Some(to) = SpawnActorStart::find_vertex(graph, from, level.id) else {
      return Err(XrfError::invalid(format!("The start level {start} has no game vertex")));
    };
    let vertex = &graph.vertices[usize::from(to)];

    fields.game_vertex_id = Some(to);
    fields.level_vertex_id = Some(vertex.level_vertex_id);
    actor.set_built_fields(&fields);
    actor.move_to(vertex.level_point, actor.header.direction);

    Ok(())
  }

  /// Sorts patrols by name, refusing a repeated name.
  ///
  /// xrAI writes them in name allocation order. The engine keys them by string address on load, so any order works.
  fn sort_patrols(patrols: &mut [Patrol]) -> XrfResult {
    patrols.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));

    match patrols.windows(2).find(|pair| pair[0].name == pair[1].name) {
      Some(pair) => Err(XrfError::invalid(format!("Two patrols are named {}", pair[0].name))),
      None => Ok(()),
    }
  }

  /// Derives the spawn's GUID from its content, written with a nil GUID.
  fn derive_guid(spawn: &SpawnFile) -> XrfResult<Uuid> {
    let mut guid: ContentGuid = ContentGuid::new();

    spawn.write_to(&mut guid)?;

    Ok(Uuid::from_bytes(guid.finish()))
  }
}
