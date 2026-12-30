use std::sync::Arc;

use xray_omf::OmfFile;
use xray_skeleton::{SkeletonMotion, SkeletonMotionBank, SkeletonMotionFlag, SkeletonMotionPayload, SkeletonPart};
use xrf_error::XrfResult;
use xrf_skeleton::{Clip, ClipMark, ClipMask, ClipSet};

use crate::bank_tracks::BankTracks;

/// Reads X-Ray's motions as clips, which play as the engine plays the motions.
pub struct XrayClipImport;

impl XrayClipImport {
  /// Partition of a motion that plays on all of them, `BI_NONE`.
  const EVERY_PART: u16 = u16::MAX;

  /// Reads the clips of an animation file from its bytes.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not parse.
  pub fn read_omf(bytes: Vec<u8>) -> XrfResult<ClipSet> {
    Ok(Self::read_bank(OmfFile::read_from_bytes(bytes)?.bank))
  }

  /// Reads the clips of a motion bank. Their keys stay in the bank, which may be shared, until a clip plays.
  pub fn read_bank(bank: impl Into<Arc<SkeletonMotionBank>>) -> ClipSet {
    let bank: Arc<SkeletonMotionBank> = bank.into();
    let run_count: usize = bank.get_bones_count();
    let mut bones: Vec<String> = vec![String::new(); run_count];

    // Runs go to bones by number, whatever the order in which a partition lists its bones.
    for bone in bank.parts.iter().flat_map(|part| &part.bones) {
      if let Some(name) = bones.get_mut(bone.run as usize) {
        name.clone_from(&bone.name);
      }
    }

    ClipSet {
      clips: bank.motions.iter().map(Self::read_clip).collect(),
      masks: bank.parts.iter().map(Self::read_mask).collect(),
      bones,
      tracks: Box::new(BankTracks { bank, run_count }),
    }
  }

  /// Reads how a motion plays, with the numbers the engine keeps of its definition.
  fn read_clip(SkeletonMotion { definition, payload }: &SkeletonMotion) -> Clip {
    Clip {
      frame_rate: SkeletonMotionPayload::SAMPLE_FPS,
      frame_count: payload.count,
      speed: definition.get_playback_speed(),
      blend_in_rate: definition.get_engine_accrue(),
      blend_out_rate: definition.get_engine_falloff(),
      is_looped: !SkeletonMotionFlag::StopAtEnd.is_set_in(definition.flags),
      mask: Some(definition.bone_or_part).filter(|part| *part != Self::EVERY_PART),
      marks: definition
        .marks
        .iter()
        .flat_map(|mark| {
          mark.intervals.iter().map(|(start, end)| ClipMark {
            name: mark.name.clone(),
            start: *start,
            end: *end,
          })
        })
        .collect(),
      name: definition.name.clone(),
    }
  }

  fn read_mask(part: &SkeletonPart) -> ClipMask {
    ClipMask {
      name: part.name.clone(),
      bones: part.bones.iter().map(|bone| bone.name.clone()).collect(),
    }
  }
}
