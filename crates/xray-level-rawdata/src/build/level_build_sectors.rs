use xray_editable_level::EditableSectorObject;
use xrf_collections::HashMap;
use xrf_math::{Aabb, Sphere, Vector3d};

use crate::build::level_build_visibility::LevelBuildVisibility;

/// Sectors of a scene, numbered in its order (`SceneBuilder::RenumerateSectors`).
///
/// The default sector is the one marked so, else one past the last. A sector's volume is the box of its items' placed
/// mesh boxes (`CSector::UpdateVolume`).
pub(crate) struct LevelBuildSectors {
  numbers: HashMap<String, u16>,
  /// First sector naming each item, by object name and mesh name.
  items: HashMap<(String, String), u16>,
  volumes: Vec<Option<(Aabb, Sphere)>>,
  default: u16,
}

impl LevelBuildSectors {
  /// Most sectors a dynamic light names, the capacity of `svector<u16, 16>`.
  const LIGHT_SECTORS: usize = 16;

  /// Numbers `sectors`; `place` returns an item's placed mesh box, or `None` to leave it out of the volume.
  pub(crate) fn new(sectors: &[EditableSectorObject], place: impl Fn(&str, &str) -> Option<Aabb>) -> Self {
    let mut numbers: HashMap<String, u16> = HashMap::with_capacity(sectors.len());
    let mut items: HashMap<(String, String), u16> = HashMap::new();
    let mut volumes: Vec<Option<(Aabb, Sphere)>> = Vec::with_capacity(sectors.len());
    let mut default: Option<u16> = None;

    for (sector, number) in sectors.iter().zip(0u16..) {
      numbers.insert(sector.object.name.clone(), number);

      if sector.is_default {
        default = Some(number);
      }

      let mut volume: Option<Aabb> = None;

      for item in &sector.items {
        items.entry((item.object.clone(), item.mesh.clone())).or_insert(number);

        if let Some(placed) = place(&item.object, &item.mesh) {
          match &mut volume {
            Some(volume) => {
              volume.include_point(&placed.min);
              volume.include_point(&placed.max);
            }
            None => volume = Some(placed),
          }
        }
      }

      volumes.push(volume.map(|volume| (volume, volume.get_bounding_sphere())));
    }

    Self {
      numbers,
      items,
      volumes,
      default: default.unwrap_or_else(|| u16::try_from(sectors.len()).unwrap_or(u16::MAX)),
    }
  }

  pub(crate) fn get_number(&self, name: &str) -> Option<u16> {
    self.numbers.get(name).copied()
  }

  /// Returns the first sector naming the mesh of a placed object, else the default (`PortalUtils.FindSector`).
  pub(crate) fn find(&self, object: &str, mesh: &str) -> u16 {
    self
      .items
      .get(&(object.to_owned(), mesh.to_owned()))
      .copied()
      .unwrap_or(self.default)
  }

  /// Returns the first sector other than the default that holds the sphere's centre, else the default
  /// (`SceneBuilder::CalculateSector`).
  pub(crate) fn calculate(&self, center: &Vector3d, radius: f32) -> u16 {
    (0..self.volumes.len())
      .filter_map(|index| u16::try_from(index).ok())
      .find(|number| {
        *number != self.default
          && matches!(
            self.intersect(*number, center, radius),
            LevelBuildVisibility::PartialInside | LevelBuildVisibility::Fully
          )
      })
      .unwrap_or(self.default)
  }

  /// Returns the sectors a dynamic light reaches, at most 16: those holding `center`, then those its `radius` reaches
  /// from outside (`SceneBuilder::BuildLight`).
  ///
  /// A scene without sectors gives the default alone. An empty list means the light reaches none, which the Build
  /// refuses.
  pub(crate) fn get_light_sectors(&self, center: &Vector3d, radius: f32) -> Vec<u16> {
    if self.volumes.is_empty() {
      return vec![self.default];
    }

    let numbers = || (0..self.volumes.len()).filter_map(|index| u16::try_from(index).ok());
    let inside = numbers().filter(|number| {
      matches!(
        self.intersect(*number, center, radius),
        LevelBuildVisibility::PartialInside | LevelBuildVisibility::Fully
      )
    });
    let outside =
      numbers().filter(|number| self.intersect(*number, center, radius) == LevelBuildVisibility::PartialOutside);

    inside.chain(outside).take(Self::LIGHT_SECTORS).collect()
  }

  /// Tests a sphere against the volume of sector `number` (`CSector::Intersect`).
  fn intersect(&self, number: u16, center: &Vector3d, radius: f32) -> LevelBuildVisibility {
    let Some(Some((volume, sphere))) = self.volumes.get(usize::from(number)) else {
      return LevelBuildVisibility::None;
    };
    let distance: f32 = sphere.center.distance(center);
    let half: Vector3d = &volume.get_size() * 0.5;
    let is_in_sphere: bool = distance + radius < sphere.radius && radius > half.x && radius > half.y && radius > half.z;
    let is_contained: bool = (volume.min.x..=volume.max.x).contains(&center.x)
      && (volume.min.y..=volume.max.y).contains(&center.y)
      && (volume.min.z..=volume.max.z).contains(&center.z);

    match (is_contained, is_in_sphere) {
      (true, true) => LevelBuildVisibility::Fully,
      (true, false) => LevelBuildVisibility::PartialInside,
      (false, _) if distance < radius + sphere.radius => LevelBuildVisibility::PartialOutside,
      (false, _) => LevelBuildVisibility::None,
    }
  }
}
