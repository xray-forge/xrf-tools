use xray_skeleton::{SkeletonBoneMotion, SkeletonMotion, SkeletonMotionBank, SkeletonMotionPayload, SkeletonPart};
use xrf_collections::{BTreeMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::animation::{Channel, Interpolation, Property, Sampler, Target};
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Accessor, Animation, Index, Node};
use xrf_math::Quaternion;
use xrf_model_definition::{ClipDefinition, ClipSetDefinition};
use xrf_vfs::XrayLogicalPath;

use crate::clip::clip_keys::ClipKeys;
use crate::clip::clip_track::ClipTrack;
use crate::definition::clip_reader::ClipReader;
use crate::definition::definition_name::DefinitionName;
use crate::definition::model_bones::ModelBones;
use crate::model_skeleton::ModelSkeleton;

/// Motions of a bank as clips of a document that holds the skeleton they move.
pub(crate) struct ModelClips {
  /// Start of every clip's name.
  prefix: String,
  tracks: Vec<ClipTrack>,
  keys: ClipKeys,
  reader: ClipReader,
  /// Playback settings of each clip.
  clips: Vec<ClipDefinition>,
  /// Names of the motions so far, in lower case.
  names: HashSet<String>,
  /// Clips, and the bones whose translation was left out of them because it is not a number.
  pub(crate) skipped_translations: BTreeMap<String, Vec<String>>,
}

impl ModelClips {
  /// Creates the clips of a bank with the partitions `parts`, over the nodes `skeleton` has for `bones`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bank moves no bone, moves one twice, or names one that is not there.
  pub(crate) fn new(
    prefix: String,
    skeleton: &ModelSkeleton,
    bones: &ModelBones<'_>,
    parts: &[SkeletonPart],
  ) -> XrfResult<Self> {
    let mut tracks: Vec<ClipTrack> = Vec::with_capacity(SkeletonPart::count_bones(parts));
    let mut moved: HashSet<usize> = HashSet::default();

    for moving in parts.iter().flat_map(|it| &it.bones) {
      let bone: usize = bones.find(&moving.name).ok_or_else(|| {
        XrfError::invalid(format!(
          "The motions move the bone '{}', which the model does not have",
          moving.name
        ))
      })?;

      if !moved.insert(bone) {
        return Err(XrfError::invalid(format!(
          "The motions move the bone '{}' twice",
          moving.name
        )));
      }

      tracks.push(ClipTrack {
        bone: bones.names[bone].clone(),
        node: skeleton.get_node(bone),
        run: moving.run as usize,
      });
    }

    if tracks.is_empty() {
      return Err(XrfError::invalid("The motions move no bone"));
    }

    Ok(Self {
      prefix,
      tracks,
      keys: ClipKeys::default(),
      reader: ClipReader::new(bones, parts),
      clips: Vec::new(),
      names: HashSet::default(),
      skipped_translations: BTreeMap::new(),
    })
  }

  /// Adds every motion of `bank`.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::push`] does.
  pub(crate) fn push_bank(&mut self, builder: &mut GltfBuilder, bank: &SkeletonMotionBank) -> XrfResult {
    let names: Vec<&str> = bank.list_motion_names().collect();

    for (motion, name) in bank.motions.iter().zip(DefinitionName::clean_all(&names)) {
      self.push(builder, motion, &name)?;
    }

    Ok(())
  }

  /// Adds a motion as the clip `clip`.
  ///
  /// # Errors
  ///
  /// Returns an error when an earlier motion has its name, or its keys do not decode or are no rotations.
  pub(crate) fn push(&mut self, builder: &mut GltfBuilder, motion: &SkeletonMotion, clip: &str) -> XrfResult {
    let name: &str = motion.get_name();

    if !self.names.insert(name.to_lowercase()) {
      return Err(XrfError::invalid(format!("Two motions are named '{name}'")));
    }

    self
      .push_clip(builder, motion, clip)
      .map_err(|error| XrfError::invalid(format!("Motion '{name}' cannot be imported: {error}")))?;
    self.clips.push(self.reader.read(motion, clip));

    Ok(())
  }

  /// Returns how the clips of the file at `glb` play.
  pub(crate) fn into_set(self, glb: &XrayLogicalPath) -> ClipSetDefinition {
    ClipSetDefinition {
      source: glb.as_str().to_owned(),
      prefix: self.prefix,
      rate: SkeletonMotionPayload::SAMPLE_FPS,
      clips: self.clips,
    }
  }

  fn push_clip(&mut self, builder: &mut GltfBuilder, motion: &SkeletonMotion, clip: &str) -> XrfResult {
    let name: String = format!("{}{clip}", self.prefix);
    let runs: Vec<SkeletonBoneMotion> = motion.payload.decode_bone_motions(self.tracks.len())?;
    let mut channels: Vec<Channel> = Vec::with_capacity(self.tracks.len() * 2);
    let mut samplers: Vec<Sampler> = Vec::with_capacity(self.tracks.len() * 2);
    let mut add = |node: Index<Node>, path: Property, input: Index<Accessor>, output: Index<Accessor>| {
      channels.push(Channel {
        sampler: Index::new(samplers.len() as u32),
        target: Target {
          extensions: None,
          extras: Default::default(),
          node,
          path: Checked::Valid(path),
        },
        extensions: None,
        extras: Default::default(),
      });
      samplers.push(Sampler {
        extensions: None,
        extras: Default::default(),
        input,
        interpolation: Checked::Valid(Interpolation::Linear),
        output,
      });
    };

    let count: usize = motion.payload.count as usize;
    // Then no bone has a key at the end, and one is held by two keys to keep the clip's length.
    let mut is_end_missing: bool = count > 1
      && runs
        .iter()
        .all(|it| it.rotations.len() < count && it.translations.len() < count);

    for track in &self.tracks {
      let run: &SkeletonBoneMotion = runs
        .get(track.run)
        .ok_or_else(|| XrfError::invalid(format!("bone '{}' has no keys", track.bone)))?;
      let (times, rotations): (Index<Accessor>, Vec<Quaternion>) = if std::mem::take(&mut is_end_missing) {
        (
          self.keys.push_ends(builder, count),
          [run.rotations.as_slice(); 2].concat(),
        )
      } else {
        (
          self.keys.push_times(builder, run.rotations.len()),
          run.rotations.clone(),
        )
      };
      let rotations: Index<Accessor> = self
        .keys
        .push_rotations(builder, &rotations)
        .map_err(|error| XrfError::invalid(format!("bone '{}': {error}", track.bone)))?;

      add(track.node, Property::Rotation, times, rotations);

      match self.keys.push_translations(builder, &run.translations) {
        Some(translations) => add(
          track.node,
          Property::Translation,
          self.keys.push_times(builder, run.translations.len()),
          translations,
        ),
        // The bone then stays where its bind pose has it.
        None => self
          .skipped_translations
          .entry(name.clone())
          .or_default()
          .push(track.bone.clone()),
      }
    }

    builder.push(Animation {
      extensions: None,
      extras: Default::default(),
      channels,
      name: Some(name),
      samplers,
    });

    Ok(())
  }
}
