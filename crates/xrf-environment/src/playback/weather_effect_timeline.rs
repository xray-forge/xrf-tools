use xrf_math::EPS;

use crate::mixer::WeatherMixer;
use crate::playback::weather_effect_start::WeatherEffectStart;
use crate::playback::weather_pair::WeatherPair;
use crate::playback::weather_played_keyframe::WeatherPlayedKeyframe;
use crate::weather::WeatherTime;

/// A weather effect laid over the cycle from its start time, as `SetWeatherFX` does except across midnight.
#[derive(Clone, Debug, PartialEq)]
pub struct WeatherEffectTimeline {
  pub name: String,
  /// Sorted by time of day: the lead-in, the effect's own keyframes, and the way back into the cycle.
  pub keyframes: Vec<WeatherPlayedKeyframe>,
  /// The first pair it blends: the lead-in and the cycle's next keyframe, `C0` and `C1`.
  pub start: [WeatherPlayedKeyframe; 2],
  /// The pair the cycle continues with after the effect, `WFX_end_desc`.
  pub end: [WeatherPlayedKeyframe; 2],
  /// Game seconds from its start until the cycle continues, `wfx_time`.
  pub duration: f32,
}

impl WeatherEffectTimeline {
  /// `WFX_TRANS_TIME`: real seconds of the lead-in, and of the way back into the cycle.
  pub const TRANSITION: f32 = 5.0;

  /// Lays an effect over a cycle as `SetWeatherFX` does, or returns `None` where either has no keyframes.
  ///
  /// The cycle's current pair keeps its weight at the start and reaches its second keyframe one transition later. The
  /// effect's keyframes follow, that second keyframe standing in for the effect's first, as in the engine.
  ///
  /// One transition after the effect's last keyframe comes the cycle's first keyframe at or after it. The cycle
  /// continues from that keyframe and the next.
  pub fn new(start: WeatherEffectStart<'_>) -> Option<Self> {
    let WeatherEffectStart {
      name,
      effect,
      cycle,
      current: [a, b],
      time,
      factor,
    } = start;

    if effect.is_empty() || cycle.is_empty() {
      return None;
    }

    let rewind: f32 = Self::TRANSITION * factor;
    let begin: f32 = time + rewind;
    // Deliberately wrapped past midnight, where the engine divides by the raw difference and leads in backwards.
    let to_next: f32 = WeatherMixer::get_elapsed(WeatherTime::of_day(time), WeatherTime::of_day(b.time));
    let length: f32 = WeatherMixer::get_elapsed(WeatherTime::of_day(a.time), WeatherTime::of_day(b.time));
    // Moves the first keyframe back so that the weight at the start does not change.
    let lead_in: WeatherPlayedKeyframe = a.at(WeatherTime::of_day(if to_next < EPS {
      time
    } else {
      time - ((rewind / to_next) * length - rewind)
    }));
    let played: Vec<WeatherPlayedKeyframe> = std::iter::once(b.at(WeatherTime::of_day(begin)))
      .chain(
        effect[1..]
          .iter()
          .map(|keyframe| keyframe.at(WeatherTime::of_day(begin + keyframe.time))),
      )
      .collect();
    let last: f32 = begin + effect.last().filter(|_| effect.len() > 1).map_or(0.0, |it| it.time);
    // `SelectEnv` twice: the cycle's first keyframe at or after the effect's last, and the one after that.
    let back: &WeatherPlayedKeyframe = WeatherPair::select_next(cycle, WeatherTime::of_day(last)).unwrap_or(b);
    let after: &WeatherPlayedKeyframe =
      WeatherPair::select_next(cycle, WeatherTime::of_day(back.time + 0.5)).unwrap_or(back);
    let start: [WeatherPlayedKeyframe; 2] = [lead_in.clone(), played[0].clone()];
    let mut keyframes: Vec<WeatherPlayedKeyframe> = std::iter::once(lead_in)
      .chain(played)
      .chain(std::iter::once(back.at(WeatherTime::of_day(last + rewind))))
      .collect();

    keyframes.sort_by(|first, second| first.time.total_cmp(&second.time));

    Some(Self {
      name: name.to_owned(),
      keyframes,
      start,
      end: [back.clone(), after.clone()],
      duration: last + rewind - time,
    })
  }
}
