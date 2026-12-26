use xrf_math::Vector2d;

/// Lightmap page and corner coordinates of each mesh face, with no page for a face in no chart.
#[derive(Clone, Debug, PartialEq)]
pub struct LightmapFaces {
  pub pages: Vec<Option<u32>>,
  pub coordinates: Vec<[Vector2d; 3]>,
}

impl LightmapFaces {
  /// Returns the texture names of `page`, `lmap#N_1` and `lmap#N_2` with `N` counted from 1 (`CLightmap::Save`).
  pub(crate) fn get_textures(page: u32) -> [String; 2] {
    [1, 2].map(|layer| format!("lmap#{}_{layer}", page + 1))
  }
}
