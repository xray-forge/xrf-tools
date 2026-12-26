use std::time::{Duration, Instant};

use xrf_game_objects::TeleportKind;
use xrf_renderer_contract::RenderSettleReport;

/// Black cover of the drawn view that hides a jump, such as a long or scripted teleport.
///
/// It is fully black from the request until the renderer reports the jump's cut settled (`RenderSettleReport`), or
/// until `DEADLINE`, and then fades out over `FADE`. The drawn frame reads the fade with its camera, so the frame that
/// shows the new place is already black.
///
/// The cover takes the view's next jump as its own and draws it as a cut. It waits for that cut by its number, so an
/// earlier cut that settles late never lifts it. A newly shown level is identified by its scene instead: jumps drawn
/// before it belong to the old level, and its first frame is a cut.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GameCover {
  hold: Option<CoverHold>,
}

/// Active cover: its start, the cut it waits for, and the start of its fade, if any.
#[derive(Clone, Copy, Debug)]
struct CoverHold {
  asked: Instant,
  cut: CoverCut,
  lifted: Option<Instant>,
}

/// Cut a cover waits for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CoverCut {
  /// View's next jump, not drawn yet.
  Awaited,
  /// Jump drawn as a cut by this frame, not numbered yet.
  Taken,
  /// Number the drawn frame declared for the jump's cut.
  Numbered(u64),
  /// Level not shown yet.
  Level,
  /// First cut of the newly shown level's scene, the only one the view reports.
  Scene,
}

impl GameCover {
  /// Longest time a cover stays fully black, for a jump that never settles.
  pub(crate) const DEADLINE: Duration = Duration::from_secs(1);
  /// Time the cover takes to fade out.
  pub(crate) const FADE: Duration = Duration::from_millis(300);

  /// Covers the view from `now` until the cut of its next jump settles, replacing any earlier cover.
  pub(crate) fn ask(&mut self, now: Instant) {
    self.hold = Some(CoverHold {
      asked: now,
      cut: CoverCut::Awaited,
      lifted: None,
    });
  }

  /// Covers the view from `now` for a level about to be shown, replacing any earlier cover.
  ///
  /// It lifts once [`Self::show_level`] was called and the level's scene settled its first cut.
  pub(crate) fn ask_level(&mut self, now: Instant) {
    self.hold = Some(CoverHold {
      asked: now,
      cut: CoverCut::Level,
      lifted: None,
    });
  }

  /// Notes that the level the cover waits for shows from `now`, from which the deadline counts.
  pub(crate) fn show_level(&mut self, now: Instant) {
    if let Some(hold) = self.hold.as_mut()
      && hold.cut == CoverCut::Level
    {
      hold.asked = now;
      hold.cut = CoverCut::Scene;
    }
  }

  /// Removes the cover at once, as for a refused jump.
  pub(crate) fn withdraw(&mut self) {
    self.hold = None;
  }

  /// Returns the jump a frame must draw for its `teleport`: a cut when the cover takes it as its own, else unchanged.
  pub(crate) fn take_teleport(&mut self, teleport: Option<TeleportKind>) -> Option<TeleportKind> {
    match (teleport, self.hold.as_mut()) {
      (Some(_), Some(hold)) if hold.cut == CoverCut::Awaited && hold.lifted.is_none() => {
        hold.cut = CoverCut::Taken;

        Some(TeleportKind::Cut)
      }
      _ => teleport,
    }
  }

  /// Records `cut` as the number of the cover's own cut, when it took this frame's jump.
  pub(crate) fn number_cut(&mut self, cut: u64) {
    if let Some(hold) = self.hold.as_mut()
      && hold.cut == CoverCut::Taken
    {
      hold.cut = CoverCut::Numbered(cut);
    }
  }

  /// Advances the cover to `now` with the renderer's `settle`.
  ///
  /// It lifts once its cut settled or the deadline passed, and is removed once faded.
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

  /// Returns the share a frame drawn at `now` fades to black, from 0 without a cover to 1.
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
