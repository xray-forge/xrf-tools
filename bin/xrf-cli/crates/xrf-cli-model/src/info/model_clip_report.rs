use serde::Serialize;
use xrf_collections::HashSet;
use xrf_error::XrfResult;
use xrf_gltf::animation::{Interpolation, Property};
use xrf_gltf::{Animation, GltfFile};
use xrf_math::glam::{DQuat, DVec3};

use crate::info::number_text::NumberText;

/// Clip of a glTF model.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelClipReport {
  pub(crate) name: String,
  /// Seconds to its last key.
  length: f64,
  /// Number of nodes that it has keys for.
  nodes: usize,
  keys: usize,
  /// Degrees that all nodes turn from key to key.
  turned: f64,
  /// Metres that all nodes move from key to key.
  moved: f64,
}

impl ModelClipReport {
  /// Measures `clip`.
  ///
  /// # Errors
  ///
  /// Returns an error when an array of it does not read.
  pub(crate) fn read(file: &GltfFile, clip: &Animation<'_>) -> XrfResult<Self> {
    let mut nodes: HashSet<usize> = HashSet::default();
    let mut report: Self = Self {
      name: String::from(clip.name().unwrap_or("a clip without a name")),
      length: 0.0,
      nodes: 0,
      keys: 0,
      turned: 0.0,
      moved: 0.0,
    };

    for channel in clip.channels() {
      let sampler = channel.sampler();
      let times: Vec<f32> = file.read_numbers(&sampler.input())?;
      let numbers: Vec<f32> = file.read_numbers(&sampler.output())?;
      // The value of a spline's key is between its two tangents.
      let (first, step): (usize, usize) = match sampler.interpolation() {
        Interpolation::CubicSpline => (1, 3),
        Interpolation::Linear | Interpolation::Step => (0, 1),
      };

      nodes.insert(channel.target().node().index());
      report.keys += times.len();
      report.length = times.iter().copied().map(f64::from).fold(report.length, f64::max);

      match channel.target().property() {
        Property::Rotation => {
          let turns: Vec<DQuat> = numbers
            .as_chunks::<4>()
            .0
            .iter()
            .skip(first)
            .step_by(step)
            .map(|it| DQuat::from_array(it.map(f64::from)).normalize())
            .collect();

          report.turned += turns
            .array_windows()
            .map(|[from, to]| from.angle_between(*to).to_degrees())
            .sum::<f64>();
        }
        Property::Translation => {
          let places: Vec<DVec3> = numbers
            .as_chunks::<3>()
            .0
            .iter()
            .skip(first)
            .step_by(step)
            .map(|it| DVec3::from_array(it.map(f64::from)))
            .collect();

          report.moved += places.array_windows().map(|[from, to]| from.distance(*to)).sum::<f64>();
        }
        Property::Scale | Property::MorphTargetWeights => {}
      }
    }

    report.nodes = nodes.len();

    Ok(report)
  }

  /// Formats the clip as a line, without its keys, whose number Blender changes with every bone and frame it bakes.
  pub(crate) fn format_line(&self) -> String {
    format!(
      "  {}: {} s, {} nodes, turning {} degrees and moving {} m",
      self.name,
      NumberText::format(self.length, 3),
      self.nodes,
      NumberText::format(self.turned, 0),
      NumberText::format(self.moved, 2)
    )
  }
}
