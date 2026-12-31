use xrf_collections::HashMap;
use xrf_collections::hash_map::Entry;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::animation::{Property, Sampler};
use xrf_gltf::{Accessor, GltfFile};
use xrf_math::glam::{DQuat, DVec3, DVec4, Vec4Swizzles};
use xrf_math::{Quaternion, Vector3d};
use xrf_skeleton::{ClipTrack, ClipTrackSource};

use crate::clip::bone_space::BoneSpace;
use crate::clip::clip_frames::ClipFrames;
use crate::clip::key_curve::KeyCurve;

/// Keys of the clips of a glTF file, sampled a clip at a time at each frame.
pub(crate) struct GltfTracks {
  pub(crate) file: GltfFile,
  /// Frames a second.
  pub(crate) rate: f32,
  /// Frames that each clip is read from.
  pub(crate) clips: Vec<ClipFrames>,
  /// Space of each bone, or `None` for one that cannot be moved.
  pub(crate) spaces: Vec<Option<BoneSpace>>,
  /// Place in the list of each node that is a bone, by the node's index in the file.
  pub(crate) nodes: HashMap<usize, usize>,
}

impl GltfTracks {
  /// Largest difference of a scale from one that is none.
  const SCALE_TOLERANCE: f32 = 1e-4;

  /// Returns the rotations that sampled quaternions are, none of which has to be of unit length.
  fn read_rotations(values: Vec<DVec4>, space: &BoneSpace) -> XrfResult<Vec<Quaternion>> {
    values
      .into_iter()
      .map(|it| {
        it.try_normalize()
          .map(|it| space.turn(DQuat::from_vec4(it)))
          .ok_or_else(|| XrfError::invalid("it has a key that is no rotation"))
      })
      .collect()
  }

  /// Returns the vectors that `convert` makes of sampled ones.
  fn read_vectors(values: Vec<DVec4>, convert: impl Fn(DVec3) -> Vector3d) -> XrfResult<Vec<Vector3d>> {
    values
      .into_iter()
      .map(|it| convert(it.xyz()))
      .map(|it| {
        it.to_array()
          .iter()
          .all(|it| it.is_finite())
          .then_some(it)
          .ok_or_else(|| XrfError::invalid("it has a key that is no number"))
      })
      .collect()
  }
}

impl ClipTrackSource for GltfTracks {
  fn read_tracks(&self, clip: usize) -> XrfResult<Vec<ClipTrack>> {
    let Some((animation, count)) = self
      .clips
      .get(clip)
      .and_then(|it| Some((self.file.get_document().animations().nth(it.animation)?, it.count)))
    else {
      return Err(XrfError::not_found(format!("Clip {clip} has no tracks")));
    };
    let rate: f64 = self.rate.into();
    let mut tracks: Vec<ClipTrack> = vec![ClipTrack::default(); self.spaces.len()];
    // Frames of the keys by the array of their times, which the tracks of a clip mostly share.
    let mut frames: HashMap<usize, Vec<f64>> = HashMap::default();

    for channel in animation.channels() {
      let Some((bone, space)) = self
        .nodes
        .get(&channel.target().node().index())
        .and_then(|it| Some((*it, self.spaces[*it].as_ref()?)))
      else {
        continue;
      };
      let track: &mut ClipTrack = &mut tracks[bone];
      let sampler: Sampler<'_> = channel.sampler();
      let mut sample = || -> XrfResult<Vec<DVec4>> {
        let times: Accessor<'_> = sampler.input();
        let frames: &[f64] = match frames.entry(times.index()) {
          Entry::Occupied(entry) => entry.into_mut(),
          Entry::Vacant(entry) => entry.insert(KeyCurve::read_frames(&self.file, &times, rate)?),
        };

        Ok(KeyCurve::read(&self.file, &sampler, frames, rate)?.sample(count))
      };

      match channel.target().property() {
        Property::Rotation => track.rotations = Self::read_rotations(sample()?, space)?,
        Property::Translation => track.translations = Self::read_vectors(sample()?, |it| space.place(it))?,
        Property::Scale => {
          track.scales = Self::read_vectors(sample()?, |it| space.resize(it))?;

          // Editors write the scale of every bone, though few clips change one.
          if track
            .scales
            .iter()
            .all(|it| it.distance(&Vector3d::ONE) <= Self::SCALE_TOLERANCE)
          {
            track.scales.clear();
          }
        }
        Property::MorphTargetWeights => continue,
      }

      space.complete(track);
    }

    Ok(tracks)
  }
}
