use xray_level::LevelWallmarksFile;
use xrf_collections::{HashMap, HashSet};
use xrf_math::Vector3d;

/// Index of a level's wall marks that finds their copies among the static render triangles.
///
/// The Build writes every decal both to `level.wallmarks` and into the static faces
/// (`ESceneWallmarkTool::ExportStatic`), so a scene keeping the copies would draw each decal twice.
pub struct LevelDecalIndex {
  /// Centres of the decal triangles, by lowercased texture and by cell of [`Self::REACH`].
  centres: HashMap<String, HashMap<[i32; 3], Vec<Vector3d>>>,
  textures: HashSet<String>,
}

impl LevelDecalIndex {
  /// Largest distance, in metres, between the centres of a decal triangle and its copy.
  ///
  /// All 11,768 copies in vanilla CoP lie within it, and all but 146 within 1 mm.
  pub const REACH: f32 = 0.01;

  pub fn new(wallmarks: &LevelWallmarksFile) -> Self {
    let mut index: Self = Self {
      centres: HashMap::new(),
      textures: HashSet::new(),
    };

    for slot in &wallmarks.slots {
      let texture: String = slot.texture.to_lowercase();

      for mark in &slot.marks {
        for [a, b, c] in mark.vertices.as_chunks::<3>().0 {
          let centre: Vector3d = Self::get_centre(&[a.position, b.position, c.position]);

          index
            .centres
            .entry(texture.clone())
            .or_default()
            .entry(Self::get_cell(&centre))
            .or_default()
            .push(centre);
        }
      }

      index.textures.insert(texture);
    }

    index
  }

  /// Returns whether a static triangle copies a decal: it draws the same texture, and its centre is within
  /// [`Self::REACH`] of a decal triangle's.
  pub fn holds(&self, texture: &str, points: &[Vector3d; 3]) -> bool {
    let texture: String = texture.to_lowercase();
    let Some(cells) = self.centres.get(&texture) else {
      return false;
    };
    let centre: Vector3d = Self::get_centre(points);
    let [x, y, z] = Self::get_cell(&centre);

    (-1..=1).any(|dx| {
      (-1..=1).any(|dy| {
        (-1..=1).any(|dz| {
          cells
            .get(&[x + dx, y + dy, z + dz])
            .is_some_and(|centres| centres.iter().any(|it| (it - &centre).length() <= Self::REACH))
        })
      })
    })
  }

  /// Returns whether any wall mark draws with `texture`.
  pub fn is_decal_texture(&self, texture: &str) -> bool {
    self.textures.contains(&texture.to_lowercase())
  }

  fn get_centre(points: &[Vector3d; 3]) -> Vector3d {
    &(&(&points[0] + &points[1]) + &points[2]) / 3.0
  }

  fn get_cell(point: &Vector3d) -> [i32; 3] {
    [point.x, point.y, point.z].map(|axis| (axis / Self::REACH).floor() as i32)
  }
}
