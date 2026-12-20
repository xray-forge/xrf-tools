use std::time::{Duration, Instant};

use xrf_game_objects::TeleportKind;
use xrf_renderer_contract::RenderSettleReport;

/// Black over the drawn view across a jump its caller asked to hide, as a long or scripted teleport does: whole from
/// the frame it is asked until the renderer reports the cut that jump was drawn as settled (`RenderSettleReport`), or
/// `DEADLINE` passes, then fading back over `FADE`. The drawn frame reads it with its camera (`get_fade`) and the
/// renderer fades that frame (`CameraFrame::fade`), so the frame drawing the new place is the one blacked out; the main
/// thread moves it on (`advance`).
///
/// The view's next jump after the ask is its own, drawn as a cut however short, and it waits for that cut by the number
/// the drawn frame declared it with: an earlier cut settling, reported late, never lifts it over the place before. A
/// jump left uncovered keeps its own kind and costs its frame. A level shown anew is identified by its scene instead,
/// as a load's is: the jumps drawn before it is shown are the place left behind's, and its own first frame is a cut.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GameCover {
  hold: Option<CoverHold>,
}

/// A cover asked: when, which cut it waits for, and since when it fades, none while whole.
#[derive(Clone, Copy, Debug)]
struct CoverHold {
  asked: Instant,
  cut: CoverCut,
  lifted: Option<Instant>,
}

/// The cut a cover waits for, from the ask to its number.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CoverCut {
  /// The view's next jump, not drawn yet.
  Awaited,
  /// Its jump drawn as a cut this frame, its number to come as the frame declares it.
  Taken,
  /// Its jump's cut, by the number the drawn frame declared.
  Numbered(u64),
  /// A level to be shown anew, not shown yet.
  Level,
  /// A level shown anew, its scene the identity: settled once the scene settled its first cut, as the view reports
  /// only the scene shown.
  Scene,
}

impl GameCover {
  /// Longest a cover stays whole, so a jump that never settles still gives the view back.
  pub(crate) const DEADLINE: Duration = Duration::from_secs(1);
  /// How long it fades back once lifted.
  pub(crate) const FADE: Duration = Duration::from_millis(300);

  /// Covers the view at `now` until the cut the view's next jump is drawn as settles; a cover already up starts over.
  pub(crate) fn ask(&mut self, now: Instant) {
    self.hold = Some(CoverHold {
      asked: now,
      cut: CoverCut::Awaited,
      lifted: None,
    });
  }

  /// Covers the view at `now` for a level about to be shown anew, until [`Self::show_level`] says it is shown and its
  /// scene settled its first cut; a cover already up starts over.
  pub(crate) fn ask_level(&mut self, now: Instant) {
    self.hold = Some(CoverHold {
      asked: now,
      cut: CoverCut::Level,
      lifted: None,
    });
  }

  /// Notes at `now` that the level the cover waits for is shown, which its deadline counts from.
  pub(crate) fn show_level(&mut self, now: Instant) {
    if let Some(hold) = self.hold.as_mut()
      && hold.cut == CoverCut::Level
    {
      hold.asked = now;
      hold.cut = CoverCut::Scene;
    }
  }

  /// Takes the cover down at once, as for a jump refused.
  pub(crate) fn withdraw(&mut self) {
    self.hold = None;
  }

  /// Answers the jump a drawn frame tells (`teleport`): a cut where the cover awaits its jump and the view jumped,
  /// however short, which the cover takes for its own; else as told.
  pub(crate) fn take_teleport(&mut self, teleport: Option<TeleportKind>) -> Option<TeleportKind> {
    match (teleport, self.hold.as_mut()) {
      (Some(_), Some(hold)) if hold.cut == CoverCut::Awaited && hold.lifted.is_none() => {
        hold.cut = CoverCut::Taken;

        Some(TeleportKind::Cut)
      }
      _ => teleport,
    }
  }

  /// Notes the number the drawn frame declared its cut with (`cut`), the cover's own where it took that frame's jump.
  pub(crate) fn number_cut(&mut self, cut: u64) {
    if let Some(hold) = self.hold.as_mut()
      && hold.cut == CoverCut::Taken
    {
      hold.cut = CoverCut::Numbered(cut);
    }
  }

  /// Advances to `now` against the renderer's `settle`: lifts the cover once its cut settled or its deadline passed,
  /// and lets it go once faded.
  pub(crate) fn advance(&mut self, settle: RenderSettleReport, now: Instant) {
    let Some(hold) = self.hold.as_mut() else {
      return;
    };

    match hold.lifted {
      None => {
        let is_settled: bool = match hold.cut {
          CoverCut::Numbered(cut) => settle.settled >= cut,
          CoverCut::Scene => settle.settled > 0,
          CoverCut::Awaited | CoverCut::Taken | CoverCut::Level => false,
        };
        let is_late: bool = now.duration_since(hold.asked) >= Self::DEADLINE;

        if is_late && !is_settled {
          log::warn!(
            "The covered jump did not settle within {:?}; the cover lifts over what is drawn",
            Self::DEADLINE
          );
        }

        if is_settled || is_late {
          hold.lifted = Some(now);
        }
      }
      Some(lifted) if now.duration_since(lifted) >= Self::FADE => self.hold = None,
      Some(_) => {}
    }
  }

  /// How far a frame drawn at `now` fades to black: whole until the cover lifts, then less over `FADE`, 0 with none.
  pub(crate) fn get_fade(&self, now: Instant) -> f32 {
    match self.hold {
      None => 0.0,
      Some(CoverHold { lifted: None, .. }) => 1.0,
      Some(CoverHold {
        lifted: Some(lifted), ..
      }) => (1.0 - now.saturating_duration_since(lifted).as_secs_f32() / Self::FADE.as_secs_f32()).max(0.0),
    }
  }
}
