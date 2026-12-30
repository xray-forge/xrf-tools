use xrf_collections::{BTreeSet, HashSet};
use xrf_error::XrfResult;
use xrf_gltf::Animation;
use xrf_gltf::animation::{Interpolation, Property};
use xrf_report::Finding;

use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::clip_set_use::ClipSetUse;
use crate::verify::check::name_list::NameList;
use crate::verify::check::uneven_clips::UnevenClips;
use crate::verify::model_rule::ModelRule;

/// Check of the clips of a file against the sets that name it.
#[derive(Default)]
pub(crate) struct ClipCheck {
  /// Clips whose name starts as those of no set do.
  foreign: Vec<String>,
  uneven: Vec<UnevenClips>,
  /// Clips whose first key is after their start.
  late: Vec<String>,
  /// Clips that change the scale of a bone.
  scaled: Vec<String>,
  /// Nodes that are moved and are no bones.
  moved: BTreeSet<String>,
}

impl ClipCheck {
  /// Largest distance of a key from its frame, in frames.
  const KEY_TOLERANCE: f32 = 0.01;
  /// Largest change of a bone's scale that is none.
  const SCALE_TOLERANCE: f32 = 0.001;

  /// Reports what an export did to the clips of `model`, and what `sets` say of clips and bones it does not have.
  ///
  /// # Errors
  ///
  /// Returns an error when the keys of a clip do not read.
  pub(crate) fn check(model: &CheckedModel<'_>, sets: &[ClipSetUse<'_>], findings: &mut Vec<Finding>) -> XrfResult {
    let mut check: Self = Self::default();
    let mut names: HashSet<&str> = HashSet::default();

    for clip in model.get_document().animations() {
      let name: &str = Self::get_name(&clip);

      names.insert(name);

      // One set's prefix may start another's, so the longest tells the set.
      let set: Option<&ClipSetUse<'_>> = sets
        .iter()
        .filter(|it| name.starts_with(it.prefix))
        .max_by_key(|it| it.prefix.len());

      if set.is_none() && !sets.is_empty() {
        check.foreign.push(String::from(name));
      }

      check.read_clip(
        model,
        &clip,
        set.or(sets.first()).map_or(ClipSetUse::DEFAULT_RATE, |it| it.rate),
      )?;
    }

    check.report(sets, findings);

    for set in sets {
      Self::check_text(model, set, &names, findings);
    }

    Ok(())
  }

  fn get_name<'a>(clip: &Animation<'a>) -> &'a str {
    clip.name().unwrap_or("a clip without a name")
  }

  fn read_clip(&mut self, model: &CheckedModel<'_>, clip: &Animation<'_>, rate: f32) -> XrfResult {
    let name: &str = Self::get_name(clip);
    let is_even = |times: &[f32], rate: f32| {
      times
        .iter()
        .all(|it| (it * rate - (it * rate).round()).abs() <= Self::KEY_TOLERANCE)
    };
    // Channels that move together share their times.
    let mut read: HashSet<usize> = HashSet::default();
    let mut start: f32 = f32::INFINITY;
    let mut uneven_times: Vec<Vec<f32>> = Vec::new();
    let mut is_scaled: bool = false;

    for channel in clip.channels() {
      let sampler = channel.sampler();
      let node = channel.target().node();

      if !model.is_bone(&node) {
        self.moved.insert(String::from(CheckedModel::get_name(&node)));
      }

      if channel.target().property() == Property::Scale && !is_scaled {
        let numbers: Vec<f32> = model.file.read_numbers(&sampler.output())?;
        let is_changed = |it: &f32| (it - 1.0).abs() > Self::SCALE_TOLERANCE;

        is_scaled = if sampler.interpolation() == Interpolation::CubicSpline {
          // Each key has a tangent, its three numbers and another tangent.
          numbers
            .as_chunks::<9>()
            .0
            .iter()
            .flat_map(|it| &it[3..6])
            .any(is_changed)
        } else {
          numbers.iter().any(is_changed)
        };
      }

      if !read.insert(sampler.input().index()) {
        continue;
      }

      let times: Vec<f32> = model.file.read_numbers(&sampler.input())?;

      start = start.min(times.first().copied().unwrap_or_default());

      if !is_even(&times, rate) {
        uneven_times.push(times);
      }
    }

    if !uneven_times.is_empty() {
      let place: usize = self.uneven.iter().position(|it| it.rate == rate).unwrap_or_else(|| {
        self.uneven.push(UnevenClips::new(rate));
        self.uneven.len() - 1
      });
      let uneven: &mut UnevenClips = &mut self.uneven[place];

      uneven.names.push(String::from(name));
      uneven
        .fitting
        .retain(|rate| uneven_times.iter().all(|it| is_even(it, *rate)));
    }

    if start.is_finite() && start * rate > 0.5 {
      self.late.push(String::from(name));
    }

    if is_scaled {
      self.scaled.push(String::from(name));
    }

    Ok(())
  }

  fn report(&self, sets: &[ClipSetUse<'_>], findings: &mut Vec<Finding>) {
    if !self.foreign.is_empty() {
      let prefixes: Vec<String> = sets.iter().map(|it| String::from(it.prefix)).collect();

      findings.push(ModelRule::ForeignClip.report(format!(
        "names of {} clip(s) do not start with {}, so they are of another model or were renamed: {}",
        self.foreign.len(),
        NameList(&prefixes),
        NameList(&self.foreign)
      )));
    }

    for uneven in &self.uneven {
      let rate: f32 = uneven.rate;
      let scene: String = uneven
        .fitting
        .first()
        .map(|it| format!(". They fit {it}, as if the editor's scene ran at that"))
        .unwrap_or_default();

      findings.push(ModelRule::ClipRate.report(format!(
        "keys of {} clip(s) are not on {rate} frames a second, so poses were lost: {}{scene}. Set the scene to {rate} \
         frames a second before the import",
        uneven.names.len(),
        NameList(&uneven.names)
      )));
    }

    if !self.late.is_empty() {
      findings.push(ModelRule::LateClip.report(format!(
        "{} clip(s) have no key at their start, which is frame 0: {}",
        self.late.len(),
        NameList(&self.late)
      )));
    }

    if !self.scaled.is_empty() {
      findings.push(ModelRule::ClipTarget.report(format!(
        "{} clip(s) scale bones, which the game does not play: {}",
        self.scaled.len(),
        NameList(&self.scaled)
      )));
    }

    if !self.moved.is_empty() {
      findings.push(ModelRule::ClipTarget.report(format!(
        "clips move what is no bone, which the game does not play: {}",
        NameList(&Vec::from_iter(self.moved.iter().cloned()))
      )));
    }
  }

  /// Reports clips that a set names and the file does not have, and layers on bones it does not have.
  fn check_text(model: &CheckedModel<'_>, set: &ClipSetUse<'_>, names: &HashSet<&str>, findings: &mut Vec<Finding>) {
    let missing: Vec<String> = set
      .list_clips()
      .into_iter()
      .map(|it| format!("{}{it}", set.prefix))
      .filter(|it| !names.contains(it.as_str()))
      .collect();

    if !missing.is_empty() {
      findings.push(ModelRule::MissingClip.report(format!(
        "it has no clips {}, which {} describes",
        NameList(&missing),
        set.name
      )));
    }

    let bones: BTreeSet<&str> = model.list_bones();
    let lost: Vec<String> = set
      .collect_field("layer_bone")
      .into_iter()
      .filter(|it| !bones.contains(it))
      .map(String::from)
      .collect();

    if !lost.is_empty() {
      findings.push(ModelRule::MissingBone.report(format!(
        "it has no bones {}, which clips of {} play on as layers",
        NameList(&lost),
        set.name
      )));
    }
  }
}
