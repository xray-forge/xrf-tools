use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::animation::{Channel, Interpolation, Property};
use xrf_gltf::json::accessor::Type;
use xrf_gltf::{Animation, GltfFile};
use xrf_model_definition::{ClipDefinition, ClipSetSource, RigMask};
use xrf_skeleton::{Clip, ClipMark, ClipMask, ClipSet, ClipTrackSource};

use crate::clip::bone_space::BoneSpace;
use crate::clip::clip_frames::ClipFrames;
use crate::clip::gltf_clips::GltfClips;
use crate::clip::gltf_tracks::GltfTracks;
use crate::clip::key_curve::KeyCurve;
use crate::clip::key_times::KeyTimes;
use crate::gltf_model_import::GltfModelImport;

/// Reads the clips of a glTF file, which any skeleton with bones of the same names can play.
pub struct GltfClipImport;

impl GltfClipImport {
  /// Largest distance of a key from the frame it is taken to be on, in frames. A time is seldom an exact number.
  pub const FRAME_TOLERANCE: f64 = 0.01;
  /// Weight that a clip gains or loses in a second at most, so that a blend of no time is over within a frame.
  const FASTEST_BLEND: f32 = 1000.0;

  /// Reads the clips of `file` that are of `set`, which tells how they play, on the parts of the body that `masks` are.
  /// Their keys stay in the file until a clip plays.
  ///
  /// A rigid model has none, since nothing would play them. A clip that is a layer is left out, since nothing plays
  /// those yet.
  ///
  /// # Errors
  ///
  /// Returns an error when the bones do not read, for a clip without a name or with that of another, for one whose keys
  /// are not in the file or are too many, or for one of a mask that is not among `masks`. A key that is no rotation or
  /// number is found when its clip plays.
  pub fn read(file: GltfFile, set: &ClipSetSource, masks: &[RigMask]) -> XrfResult<ClipSet> {
    let GltfClips { bones, clips, tracks } = Self::read_clips(file, set, masks)?;

    Ok(ClipSet {
      masks: masks
        .iter()
        .map(|it| ClipMask {
          name: it.name.clone(),
          bones: it.bones.clone(),
        })
        .collect(),
      bones,
      clips: clips.into_iter().collect::<XrfResult<_>>()?,
      tracks: Box::new(tracks),
    })
  }

  /// Lists the first error of each clip, with those of keys, which [`Self::read`] leaves for when a clip plays.
  ///
  /// # Errors
  ///
  /// Returns an error when the bones do not read.
  pub fn list_errors(file: GltfFile) -> XrfResult<Vec<XrfError>> {
    let GltfClips { clips, tracks, .. } = Self::read_clips(file, &ClipSetSource::undescribed(""), &[])?;

    Ok(
      clips
        .into_iter()
        .enumerate()
        .filter_map(|(index, clip)| match clip {
          Ok(clip) => tracks
            .read_tracks(index)
            .err()
            .map(|error| XrfError::invalid(format!("Clip '{}' does not play: {error}", clip.name))),
          Err(error) => Some(error),
        })
        .collect(),
    )
  }

  /// Reads each clip of a file that is of `set`, none for a rigid model.
  fn read_clips(file: GltfFile, set: &ClipSetSource, masks: &[RigMask]) -> XrfResult<GltfClips> {
    let model: GltfModelImport<'_> = GltfModelImport::new(&file)?;
    let spaces: Vec<Option<BoneSpace>> = BoneSpace::list(&model);
    let mut times: KeyTimes<'_> = KeyTimes::new(&file, set.rate);
    let mut names: HashSet<String> = HashSet::default();
    let mut clips: Vec<XrfResult<Clip>> = Vec::new();
    let mut frames: Vec<ClipFrames> = Vec::new();

    for animation in file.get_document().animations().filter(|_| !model.bones.is_empty()) {
      let clip: XrfResult<Clip> = match animation.name() {
        Some(name) => match set.find_clip(name) {
          Some(definition) if definition.layer.is_none() => {
            Self::read_clip(&model, &spaces, &animation, &mut names, &mut times)
              .and_then(|count| Self::create_clip(definition, set.rate, count, masks))
              .map_err(|reason| XrfError::invalid(format!("Clip '{name}' {reason}")))
          }
          _ => continue,
        },
        None => Err(XrfError::invalid("A clip has no name")),
      };

      frames.push(ClipFrames {
        animation: animation.index(),
        count: clip.as_ref().map_or(0, |it| it.frame_count),
      });
      clips.push(clip);
    }

    let bones: Vec<String> = model.bones.list_names().map(String::from).collect();
    let nodes: HashMap<usize, usize> = model.bones.get_nodes().clone();

    Ok(GltfClips {
      bones,
      tracks: GltfTracks {
        rate: set.rate,
        clips: frames,
        spaces,
        nodes,
        file,
      },
      clips,
    })
  }

  /// Checks a clip and returns how many frames it has. `names` are those of the clips before it. An error is phrased
  /// with the clip as the subject.
  fn read_clip(
    model: &GltfModelImport<'_>,
    spaces: &[Option<BoneSpace>],
    animation: &Animation<'_>,
    names: &mut HashSet<String>,
    times: &mut KeyTimes<'_>,
  ) -> Result<u32, String> {
    // Clips are found by their names in lower case.
    if !names.insert(animation.name().unwrap_or_default().to_lowercase()) {
      return Err(String::from("has the name of another"));
    }

    for channel in animation.channels() {
      let Some(bone) = model.bones.find(channel.target().node().index()) else {
        continue;
      };
      let moved: &str = model.bones.get(bone).name;

      if spaces[bone].is_none() {
        return Err(format!("moves {moved}, which is under an uneven or mirroring scale"));
      }

      Self::check_values(model.file, &channel).map_err(|reason| format!("moves {moved} by keys that {reason}"))?;
    }

    Self::count_frames(animation, times)
  }

  /// Creates the clip that `definition` tells of. An error is phrased with the clip as the subject.
  fn create_clip(definition: ClipDefinition, rate: f32, count: u32, masks: &[RigMask]) -> Result<Clip, String> {
    let mask: Option<u16> = match &definition.mask {
      Some(name) => Some(
        masks
          .iter()
          .position(|it| it.name == *name)
          .and_then(|it| it.try_into().ok())
          .ok_or_else(|| format!("moves the mask {name}, which the rig does not have"))?,
      ),
      None => None,
    };
    let length: f32 = count.saturating_sub(1) as f32 / rate;

    Ok(Clip {
      name: definition.name,
      frame_rate: rate,
      frame_count: count,
      speed: definition.speed,
      blend_in_rate: Self::find_blend_rate(definition.blend_in),
      blend_out_rate: Self::find_blend_rate(definition.blend_out),
      is_looped: definition.is_looped,
      mask,
      // One without an interval never happens.
      marks: definition
        .marks
        .into_iter()
        .filter_map(|it| {
          let [start, end]: [f32; 2] = it.interval?;

          Some(ClipMark {
            name: it.name,
            start: start * length,
            end: end * length,
          })
        })
        .collect(),
    })
  }

  /// Returns the weight that a blend of `seconds` changes in a second.
  fn find_blend_rate(seconds: f32) -> f32 {
    // Zero may be negative, whose inverse is too.
    if seconds > 0.0 {
      seconds.recip().min(Self::FASTEST_BLEND)
    } else {
      Self::FASTEST_BLEND
    }
  }

  /// Checks that a track has a value of its kind for each of its times. An error is phrased with the keys as the
  /// subject.
  fn check_values(file: &GltfFile, channel: &Channel<'_>) -> Result<(), String> {
    let sampler = channel.sampler();
    let kind: Type = match channel.target().property() {
      Property::Rotation => Type::Vec4,
      Property::Translation | Property::Scale => Type::Vec3,
      // A mesh changes by these, not a bone.
      Property::MorphTargetWeights => return Ok(()),
    };
    let each: usize = match sampler.interpolation() {
      Interpolation::CubicSpline => 3,
      Interpolation::Linear | Interpolation::Step => 1,
    };

    if sampler.output().dimensions() != kind {
      return Err(String::from("have too few or too many numbers"));
    }

    if Some(sampler.output().count()) != sampler.input().count().checked_mul(each) {
      return Err(String::from("are not as many as their times"));
    }

    file
      .check_array(&sampler.output())
      .map_err(|error| format!("do not read: {error}"))
  }

  /// Counts the frames of a clip, the last of which has its last key or is the first after it. An error is phrased with
  /// the clip as the subject.
  fn count_frames(animation: &Animation<'_>, times: &mut KeyTimes<'_>) -> Result<u32, String> {
    let mut end: f32 = 0.0;
    let mut values: usize = 0;
    let mut tracks: usize = 0;

    for channel in animation.channels() {
      end = end.max(times.find_end(&channel.sampler().input())?);
      values = values.saturating_add(channel.sampler().output().count());
      tracks += 1;
    }

    // The keys and the sampled frames are both in memory at once.
    let count: usize = (KeyCurve::find_frame(end, times.rate.into()).ceil() as usize).saturating_add(1);

    if count.saturating_mul(tracks).saturating_add(values) > GltfModelImport::MAX_ELEMENTS {
      return Err(format!(
        "has {tracks} tracks of {count} frames, more than a clip may have"
      ));
    }

    u32::try_from(count).map_err(|error| error.to_string())
  }
}
