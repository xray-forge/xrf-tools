use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::animation::{Channel, Interpolation, Property};
use xrf_gltf::json::accessor::Type;
use xrf_gltf::{Animation, GltfFile};
use xrf_model_definition::ClipSetDefinition;
use xrf_skeleton::{Clip, ClipSet};

use crate::clip::bone_space::BoneSpace;
use crate::clip::gltf_tracks::GltfTracks;
use crate::clip::key_curve::KeyCurve;
use crate::clip::key_times::KeyTimes;
use crate::gltf_model_import::GltfModelImport;

/// Reads the clips of a glTF file, which any skeleton with bones of the same names can play.
pub struct GltfClipImport;

impl GltfClipImport {
  /// Weight that a clip gains or loses in a second as it comes and goes, a quarter of a second for all of it.
  const BLEND_RATE: f32 = 4.0;

  /// Reads the clips of `file` at [`ClipSetDefinition::DEFAULT_RATE`] frames a second. Their keys stay in the file until
  /// a clip plays.
  ///
  /// The file does not tell how they play, so each plays once, on the whole body and without marks.
  ///
  /// # Errors
  ///
  /// Returns an error when the bones do not read, for a clip without a name or with that of another, or for one whose
  /// keys are not in the file or are too many. A key that is no rotation or number is found when its clip plays.
  pub fn read(file: GltfFile) -> XrfResult<ClipSet> {
    let model: GltfModelImport<'_> = GltfModelImport::new(&file)?;
    let spaces: Vec<Option<BoneSpace>> = BoneSpace::list(&model);
    let bones: Vec<String> = model.bones.list_names().map(String::from).collect();
    let nodes: HashMap<usize, usize> = model.bones.get_nodes().clone();
    let mut times: KeyTimes<'_> = KeyTimes::new(&file);
    let mut names: HashSet<String> = HashSet::default();
    let mut clips: Vec<Clip> = Vec::new();

    for animation in file.get_document().animations() {
      let name: &str = animation
        .name()
        .ok_or_else(|| XrfError::invalid("A clip has no name"))?;
      let refuse = |reason: String| XrfError::invalid(format!("Clip '{name}' {reason}"));

      // Clips are found by their names in lower case.
      if !names.insert(name.to_lowercase()) {
        return Err(refuse(String::from("has the name of another")));
      }

      for channel in animation.channels() {
        let Some(bone) = nodes.get(&channel.target().node().index()) else {
          continue;
        };

        if spaces[*bone].is_none() {
          return Err(refuse(format!(
            "moves {}, which is under an uneven or mirroring scale",
            bones[*bone]
          )));
        }

        Self::check_values(&file, &channel)
          .map_err(|reason| refuse(format!("moves {} by keys that {reason}", bones[*bone])))?;
      }

      clips.push(Self::create_clip(
        name,
        Self::count_frames(&animation, &mut times).map_err(refuse)?,
      ));
    }

    Ok(ClipSet {
      masks: Vec::new(),
      bones,
      tracks: Box::new(GltfTracks {
        rate: ClipSetDefinition::DEFAULT_RATE,
        frame_counts: clips.iter().map(|it| it.frame_count).collect(),
        spaces,
        nodes,
        file,
      }),
      clips,
    })
  }

  fn create_clip(name: &str, frame_count: u32) -> Clip {
    Clip {
      name: name.to_owned(),
      frame_rate: ClipSetDefinition::DEFAULT_RATE,
      frame_count,
      speed: 1.0,
      blend_in_rate: Self::BLEND_RATE,
      blend_out_rate: Self::BLEND_RATE,
      is_looped: false,
      mask: None,
      marks: Vec::new(),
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
    let count: usize =
      (KeyCurve::find_frame(end, ClipSetDefinition::DEFAULT_RATE.into()).ceil() as usize).saturating_add(1);

    if count.saturating_mul(tracks).saturating_add(values) > GltfModelImport::MAX_ELEMENTS {
      return Err(format!(
        "has {tracks} tracks of {count} frames, more than a clip may have"
      ));
    }

    u32::try_from(count).map_err(|error| error.to_string())
  }
}
