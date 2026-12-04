use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use rayon::iter::{IntoParallelIterator, ParallelIterator};
use xrf_game_animation::CreatureHitBoxes;
use xrf_game_objects::ObjectId;
use xrf_gamemtl::GameMtlFile;
use xrf_math::glam::Vec3;
use xrf_world::WorldLevelSource;

use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// The bone shapes of every creature that walks, read once at a new game from its visual (`CCF_Skeleton`'s source),
/// and the game material id each bone's material name has. Shared, never written during a game, so never digested: a
/// game opened from the same start reads the same.
#[derive(Default)]
pub struct GameHitBoxes {
  /// Each walking creature's shapes, one read a visual, with its display offset from its record's place, which hits
  /// count while it is drawn there.
  creatures: BTreeMap<ObjectId, (Arc<CreatureHitBoxes>, Vec3)>,
  materials: BTreeMap<String, u16>,
}

impl GameHitBoxes {
  /// Game material id of a bone material name `GMLib` does not know (`GAMEMTL_NONE_IDX`), which bullets treat as a
  /// material of shoot factor 1.
  pub const NO_MATERIAL: u16 = u16::MAX;

  /// Reads the shapes of every walking creature of `object_visuals` through `source`, each visual once on the current
  /// thread pool, and names `materials`' ids. A visual whose skeleton cannot be read gives its creatures no shapes,
  /// said once at warning level.
  pub(crate) fn read(
    object_visuals: &GameObjectVisuals,
    (source, materials): (&dyn WorldLevelSource, &GameMtlFile),
  ) -> Self {
    let walked: Vec<&GameObjectVisual> = object_visuals.iter().filter(|visual| visual.is_walked).collect();
    let names: BTreeSet<&str> = walked.iter().map(|visual| &*visual.visual).collect();
    let read: HashMap<&str, Arc<CreatureHitBoxes>> = names
      .into_par_iter()
      .filter_map(|name| match source.read_animations(name) {
        Ok(skeleton) => Some((name, Arc::new(CreatureHitBoxes::new(skeleton)))),
        Err(error) => {
          log::warn!("Visual '{name}' gives its creatures no hit boxes: {error}");

          None
        }
      })
      .collect();

    Self {
      creatures: walked
        .iter()
        .filter_map(|visual| Some((visual.id, (Arc::clone(read.get(&*visual.visual)?), visual.offset))))
        .collect(),
      materials: materials
        .materials
        .iter()
        .filter_map(|material| Some((material.name.clone(), u16::try_from(material.id).ok()?)))
        .collect(),
    }
  }

  /// Returns creature `id`'s shapes and display offset; `None` for one that does not walk or has none.
  pub fn get(&self, id: ObjectId) -> Option<&(Arc<CreatureHitBoxes>, Vec3)> {
    self.creatures.get(&id)
  }

  /// Returns the id of the game material named `name`, [`Self::NO_MATERIAL`] for one the library lacks.
  pub fn find_material(&self, name: &str) -> u16 {
    self.materials.get(name).copied().unwrap_or(Self::NO_MATERIAL)
  }

  /// Returns how many creatures have shapes.
  pub fn count(&self) -> usize {
    self.creatures.len()
  }

  /// Returns every creature with shapes, by id.
  pub fn iter(&self) -> impl Iterator<Item = (ObjectId, &(Arc<CreatureHitBoxes>, Vec3))> {
    self.creatures.iter().map(|(id, creature)| (*id, creature))
  }
}

impl Debug for GameHitBoxes {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("GameHitBoxes")
      .field("creatures", &self.creatures.len())
      .field("materials", &self.materials.len())
      .finish()
  }
}
