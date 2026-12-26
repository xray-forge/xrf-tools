use xrf_collections::HashMap;
use xrf_job::parallel::prelude::*;
use xrf_math::{EPS_S, Vector3d};

use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::split::geometry_cut::GeometryCut;
use crate::geometry::split::geometry_split_box::GeometrySplitBox;
use crate::geometry::visual::geometry_visual::GeometryVisual;
use crate::input::compiler_shaders::CompilerShaders;
use crate::light::lightmap::chart::light_chart::LightChart;
use crate::light::lightmap::chart::light_chart_scene::LightChartScene;

/// Split while the splits are cut: its faces, and the index of the chart it holds whole.
struct ChartedSplit {
  faces: Vec<u32>,
  chart: Option<usize>,
}

/// A level's rendered faces grouped into the splits that each become a visual, as xrLC groups them.
///
/// - Faces are split by material (`xrPhase_ResolveMaterials`), and a lightmapped material into its charts
///   (`xrPhase_UVmap`).
/// - A split wider than [`Self::MAXIMUM_SIZE`] or with over [`Self::HIGH_FACES`] faces is cut on its box's longest
///   axis, each half keeping at least [`Self::LOW_FACES`] (`xrPhase_Subdivide`). Each half of a chart's split gets its
///   own chart.
/// - Small splits are joined again ([`Self::merge`], `xrPhase_MergeGeometry`), up to four thirds of the high limit.
///
/// A split no axis can halve stays whole up to [`GeometryVisual::FACE_LIMIT`]. A larger one is cut by count
/// (`Self::cut_by_count`), where xrLC's 16-bit indices would wrap. xrLC also cuts a split whose chart outgrows a
/// page, which cannot happen within a chart's largest side.
///
/// Faces may land in other splits than xrLC's, because splits follow the lightmap pages and this crate packs pages its
/// own way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeometrySplits {
  /// Faces of each split, by index into the mesh's faces.
  pub splits: Vec<Vec<u32>>,
}

impl GeometrySplits {
  /// Fewest faces in a half of a cut, `c_SS_LowVertLimit`.
  pub const LOW_FACES: usize = 64;

  /// Most faces in a split before it is cut, `c_SS_HighVertLimit`.
  pub const HIGH_FACES: usize = 2 * 1024;

  /// Widest side in metres of a split's box before it is cut, `c_SS_maxsize`.
  pub const MAXIMUM_SIZE: f32 = 32.0;

  /// Creates the splits of `mesh`'s rendered faces, cut and joined, with no charts.
  pub fn of(mesh: &GeometryMesh, shaders: &CompilerShaders) -> Self {
    let mut splits: Self = Self::cut(mesh, shaders, None).splits;

    splits.merge(mesh, None);
    splits
  }

  /// Cuts `mesh`'s rendered faces into splits that are not joined yet, with lightmap charts when `scene` is given.
  ///
  /// The charts are in the order of xrLC's deflectors: a chart cut in two is removed and its halves go last.
  pub fn cut(mesh: &GeometryMesh, shaders: &CompilerShaders, scene: Option<&LightChartScene<'_>>) -> GeometryCut {
    let mut splits: Vec<ChartedSplit> = Self::by_material(mesh, shaders)
      .into_iter()
      .map(|faces| ChartedSplit { faces, chart: None })
      .collect();
    let mut charts: Vec<Option<LightChart>> = Vec::new();

    if let Some(scene) = scene {
      Self::chart(&mut splits, &mut charts, scene);
    }

    Self::subdivide(mesh, &mut splits, &mut charts, scene);

    GeometryCut {
      splits: Self {
        splits: splits.into_iter().map(|split| split.faces).collect(),
      },
      charts: charts.into_iter().flatten().collect(),
    }
  }

  /// Cuts each split of a lightmapped material into its charts (`xrPhase_UVmap`).
  ///
  /// The faces of each chart become a split at the end, in their split's order. Faces in no chart stay where they were.
  fn chart(splits: &mut Vec<ChartedSplit>, charts: &mut Vec<Option<LightChart>>, scene: &LightChartScene<'_>) {
    let mut kept: Vec<ChartedSplit> = Vec::with_capacity(splits.len());
    let mut charted: Vec<ChartedSplit> = Vec::new();
    // Charts of each split, `None` for a material that takes no lightmap.
    let cut: Vec<Option<Vec<LightChart>>> = splits
      .par_iter()
      .map(|split| {
        let material: u16 = split
          .faces
          .first()
          .map_or(0, |face| scene.mesh.faces[*face as usize].material);

        scene.is_charted(material).then(|| LightChart::cut(&split.faces, scene))
      })
      .collect();

    for (ChartedSplit { faces: split, chart }, cuts) in splits.drain(..).zip(cut) {
      let Some(cuts) = cuts else {
        kept.push(ChartedSplit { faces: split, chart });
        continue;
      };
      let owners: HashMap<u32, usize> = cuts
        .iter()
        .enumerate()
        .flat_map(|(index, cut)| cut.faces.iter().map(move |face| (*face, index)))
        .collect();
      let mut taken: Vec<Vec<u32>> = vec![Vec::new(); cuts.len()];
      let mut left: Vec<u32> = Vec::new();

      for face in split {
        match owners.get(&face) {
          Some(index) => taken[*index].push(face),
          None => left.push(face),
        }
      }

      for (cut, faces) in cuts.into_iter().zip(taken) {
        charts.push(Some(cut));
        charted.push(ChartedSplit {
          faces,
          chart: Some(charts.len() - 1),
        });
      }

      if !left.is_empty() {
        kept.push(ChartedSplit {
          faces: left,
          chart: None,
        });
      }
    }

    splits.extend(kept);
    splits.extend(charted);
  }

  /// Joins small splits as `xrPhase_MergeGeometry` does, only within one material and, when `pages` gives each face's
  /// lightmap page, one page.
  ///
  /// Each split looks for candidates only among the later splits of its own material and page, in order. That gives
  /// xrLC's choice without its search over every split.
  pub fn merge(&mut self, mesh: &GeometryMesh, pages: Option<&[Option<u32>]>) {
    // An empty split draws nothing and has no material to join by.
    let mut splits: Vec<Option<Vec<u32>>> = self
      .splits
      .drain(..)
      .filter(|split| !split.is_empty())
      .map(Some)
      .collect();
    let mut boxes: Vec<GeometrySplitBox> = splits
      .iter()
      .flatten()
      .map(|split| GeometrySplitBox::of(mesh, split))
      .collect();
    let kind = |split: &[u32]| {
      let face: u32 = split[0];

      (
        mesh.faces[face as usize].material,
        pages.and_then(|pages| pages[face as usize]),
      )
    };
    let mut kinds: HashMap<(u16, Option<u32>), Vec<usize>> = HashMap::new();

    for (index, split) in splits.iter().enumerate() {
      kinds
        .entry(kind(split.as_deref().unwrap_or_default()))
        .or_default()
        .push(index);
    }

    for index in 0..splits.len() {
      let Some(split) = splits[index].as_deref() else {
        continue;
      };
      let same: &mut Vec<usize> = kinds.get_mut(&kind(split)).expect("every split's kind");
      let mut original: Option<GeometrySplitBox> = None;

      while let Some(grown) = Self::get_mergeable_box(splits[index].as_ref().map_or(0, Vec::len), &boxes[index]) {
        let original: GeometrySplitBox = *original.get_or_insert(grown);
        let faces: usize = splits[index].as_ref().map_or(0, Vec::len);
        let mut selected: Option<(usize, f32)> = None;
        let start: usize = same.partition_point(|other| *other <= index);

        for (slot, candidate) in same.iter().enumerate().skip(start) {
          let other_faces: usize = splits[*candidate].as_ref().map_or(0, Vec::len);
          let Some(other) = Self::get_mergeable_box(other_faces, &boxes[*candidate]) else {
            continue;
          };
          let Some(volume) = Self::get_merged_volume(faces, &grown, &original, other_faces, &other) else {
            continue;
          };

          if selected.is_none_or(|(_, best)| volume < best) {
            selected = Some((slot, volume));
          }
        }

        let Some((slot, _)) = selected else {
          break;
        };
        let candidate: usize = same.remove(slot);
        let taken: Vec<u32> = splits[candidate].take().unwrap_or_default();
        let taken_box: GeometrySplitBox = boxes[candidate];

        if let Some(split) = splits[index].as_mut() {
          split.splice(0..0, taken);
        }

        boxes[index] = boxes[index].merge(&taken_box);
      }
    }

    self.splits = splits.into_iter().flatten().collect();
  }

  /// Returns one split a rendered material, in the order faces first name it (`xrPhase_ResolveMaterials`).
  fn by_material(mesh: &GeometryMesh, shaders: &CompilerShaders) -> Vec<Vec<u32>> {
    let mut slots: HashMap<u16, usize> = HashMap::new();
    let mut splits: Vec<Vec<u32>> = Vec::new();

    for (index, face) in mesh.faces.iter().enumerate() {
      if shaders.get(face.material).is_some_and(|shader| shader.is_rendered()) {
        let slot: usize = *slots.entry(face.material).or_insert_with(|| {
          splits.push(Vec::new());
          splits.len() - 1
        });

        splits[slot].push(index as u32);
      }
    }

    splits
  }

  /// Cuts splits that are too wide or hold too many faces, giving each part of a chart's split its own chart
  /// (`xrPhase_Subdivide`).
  fn subdivide(
    mesh: &GeometryMesh,
    splits: &mut Vec<ChartedSplit>,
    charts: &mut Vec<Option<LightChart>>,
    scene: Option<&LightChartScene<'_>>,
  ) {
    let mut index: usize = 0;

    while index < splits.len() {
      let split: &[u32] = &splits[index].faces;

      if split.len() < Self::LOW_FACES * 2 {
        index += 1;
        continue;
      }

      let bounds: GeometrySplitBox = GeometrySplitBox::of(mesh, split);
      let size: [f32; 3] = bounds.get_size();

      if size.iter().all(|side| *side <= Self::MAXIMUM_SIZE) && split.len() <= Self::HIGH_FACES {
        index += 1;
        continue;
      }

      let parts: Vec<Vec<u32>> = Self::halve(mesh, split, &bounds, size).map_or_else(
        || Self::cut_by_count(mesh, split, GeometryVisual::FACE_LIMIT),
        Vec::from,
      );

      if parts.len() == 1 {
        index += 1;
        continue;
      }

      let chart: Option<usize> = splits.remove(index).chart;

      for part in parts {
        let charted: Option<usize> = chart.zip(scene).map(|(chart, scene)| {
          charts[chart] = None;
          charts.push(Some(LightChart::of(part.clone(), scene)));
          charts.len() - 1
        });

        splits.push(ChartedSplit {
          faces: part,
          chart: charted,
        });
      }
    }
  }

  /// Cuts the faces of one visual into the fewest even parts of at most `most` faces.
  ///
  /// Faces are ordered by their centres along the box's longest axis, ties by index. `faces` are returned as they are
  /// when they fit in one part.
  pub(crate) fn cut_by_count(mesh: &GeometryMesh, faces: &[u32], most: usize) -> Vec<Vec<u32>> {
    if faces.len() <= most {
      return vec![faces.to_vec()];
    }

    let axis: usize = Self::get_longest_axis(GeometrySplitBox::of(mesh, faces).get_size());
    let mut placed: Vec<(f32, u32)> = faces
      .iter()
      .map(|face| (Self::get_center(mesh, *face).to_array()[axis], *face))
      .collect();

    placed.sort_unstable_by(|(first, one), (second, other)| first.total_cmp(second).then(one.cmp(other)));

    placed
      .chunks(faces.len().div_ceil(faces.len().div_ceil(most)))
      .map(|part| part.iter().map(|(_, face)| *face).collect())
      .collect()
  }

  /// Returns the longest of a box's axes, the first of equals.
  fn get_longest_axis(size: [f32; 3]) -> usize {
    if size[0] >= size[1] && size[0] >= size[2] {
      0
    } else if size[1] >= size[0] && size[1] >= size[2] {
      1
    } else {
      2
    }
  }

  /// Cuts a split into two halves of at least [`Self::LOW_FACES`] faces by their centres, or returns `None`.
  ///
  /// The first cut is the middle of the box's longest axis. Each next one moves by half the larger half's width towards
  /// it, up to ten cuts on each of the three axes. A split of at most four times the least faces gets a single try.
  fn halve(mesh: &GeometryMesh, split: &[u32], bounds: &GeometrySplitBox, size: [f32; 3]) -> Option<[Vec<u32>; 2]> {
    let mut axis: usize = Self::get_longest_axis(size);
    let [mut lower_box, mut upper_box] = bounds.halve(axis);
    let mut axes_tried: u32 = 0;
    let mut tries_on_axis: u32 = 0;

    loop {
      tries_on_axis += 1;

      let (lower, upper): (Vec<u32>, Vec<u32>) = split
        .iter()
        .partition(|face| lower_box.contains(&Self::get_center(mesh, **face)));

      if lower.len() >= Self::LOW_FACES && upper.len() >= Self::LOW_FACES {
        return Some([lower, upper]);
      }

      if tries_on_axis < 10 {
        if split.len() <= Self::LOW_FACES * 4 {
          return None;
        }

        if upper.len() > lower.len() {
          let width: f32 = upper_box.get_size()[axis];

          lower_box.max[axis] += width / 2.0;
          upper_box.min[axis] = lower_box.max[axis];
        } else {
          let width: f32 = lower_box.get_size()[axis];

          upper_box.min[axis] -= width / 2.0;
          lower_box.max[axis] = upper_box.min[axis];
        }
      } else {
        tries_on_axis = 0;
        axes_tried += 1;

        if axes_tried >= 3 {
          return None;
        }

        axis = (axis + 1) % 3;
        [lower_box, upper_box] = bounds.halve(axis);
      }
    }
  }

  /// Returns the split's box grown by `EPS_S`, or `None` for a split that needs no joining (`NeedMerge`).
  ///
  /// A split may join while it holds under three quarters of the high limit and is narrower than the size limit on some
  /// axis.
  fn get_mergeable_box(faces: usize, bounds: &GeometrySplitBox) -> Option<GeometrySplitBox> {
    if faces >= 3 * Self::HIGH_FACES / 4 {
      return None;
    }

    let grown: GeometrySplitBox = bounds.grow(EPS_S);

    grown
      .get_size()
      .iter()
      .any(|side| *side < Self::MAXIMUM_SIZE)
      .then_some(grown)
  }

  /// Returns the volume of two splits' joined box, or `None` when they may not join (`ValidateMerge`).
  ///
  /// They may join when all of these hold:
  ///
  /// - together they have at most four thirds of the high limit's faces;
  /// - every axis of the joined box is within four thirds of the size limit, or at most a metre over one part's;
  /// - the joined box has at most eight times the volume of the parts' cubes.
  fn get_merged_volume(
    faces: usize,
    bounds: &GeometrySplitBox,
    original: &GeometrySplitBox,
    other_faces: usize,
    other: &GeometrySplitBox,
  ) -> Option<f32> {
    if faces + other_faces > 4 * Self::HIGH_FACES / 3 {
      return None;
    }

    let merged: GeometrySplitBox = bounds.merge(other);
    let size: [f32; 3] = merged.get_size();
    let (original_size, other_size): ([f32; 3], [f32; 3]) = (original.get_size(), other.get_size());
    // `4 * c_SS_maxsize / 3` in unsigned integers.
    let widest: f32 = (4 * Self::MAXIMUM_SIZE as u32 / 3) as f32;

    if (0..3)
      .any(|axis| size[axis] > widest && size[axis] > original_size[axis] + 1.0 && size[axis] > other_size[axis] + 1.0)
    {
      return None;
    }

    let volume: f32 = merged.get_volume();

    (volume <= 2.0 * 2.0 * 2.0 * (bounds.get_cube().get_volume() + other.get_cube().get_volume())).then_some(volume)
  }

  /// Returns the centre of `face`, its corners summed in order and divided by three (`CalcCenter`).
  fn get_center(mesh: &GeometryMesh, face: u32) -> Vector3d {
    let [first, second, third] = mesh.faces[face as usize].get_corners(&mesh.vertices);
    let sum: Vector3d = &(&first + &second) + &third;

    Vector3d::new(sum.x / 3.0, sum.y / 3.0, sum.z / 3.0)
  }
}
