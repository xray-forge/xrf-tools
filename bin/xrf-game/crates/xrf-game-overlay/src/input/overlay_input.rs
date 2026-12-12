use std::collections::BTreeSet;

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformScancode};

use crate::input::overlay_holds::OverlayHolds;
use crate::input::overlay_keys::OverlayKeys;
use crate::input::overlay_taken::OverlayTaken;
use crate::input::overlay_view::OverlayView;

/// Platform input on its way into egui: the events not yet built, the modifiers held, and the clipboard keys pressed.
#[derive(Debug, Default)]
pub(crate) struct OverlayInput {
  /// Input not yet passed to egui, in order.
  events: Vec<egui::Event>,
  /// Held modifier keys.
  held: BTreeSet<PlatformScancode>,
  /// Characters never typed, such as the console key's own, which arrives as text with the key.
  ignored_text: &'static [char],
  /// Whether a copy was asked since the last build.
  is_copy_asked: bool,
  /// Whether a paste was asked since the last take.
  is_paste_asked: bool,
}

impl OverlayInput {
  /// Creates input dropping `ignored_text` from what is typed.
  pub(crate) fn new(ignored_text: &'static [char]) -> Self {
    Self {
      ignored_text,
      ..Self::default()
    }
  }

  /// Handles `event` in `view` under `holds`, returning what became of it: kept while anything holds, Escape asking
  /// the hold in front closed, else passed to the game. Modifiers are tracked whatever holds.
  pub(crate) fn take(&mut self, event: &PlatformEvent, view: OverlayView, holds: OverlayHolds) -> OverlayTaken {
    self.follow_modifiers(&event.kind);

    let Some(front) = holds.get_front() else {
      return OverlayTaken::Passed;
    };

    match &event.kind {
      PlatformEventKind::Key {
        scancode: OverlayKeys::CLOSE,
        is_down: true,
        ..
      } => OverlayTaken::CloseAsked(front),
      PlatformEventKind::Key {
        scancode,
        is_down,
        is_repeat,
      } => {
        if let Some(key) = OverlayKeys::get_key(*scancode) {
          let modifiers: egui::Modifiers = self.get_modifiers();

          self.events.push(egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: *is_down,
            repeat: *is_repeat,
            modifiers,
          });

          if *is_down && modifiers.command {
            self.take_clipboard_key(key);
          }
        }

        OverlayTaken::Kept
      }
      PlatformEventKind::Text { text } => {
        let text: String = text
          .chars()
          .filter(|character| !self.ignored_text.contains(character))
          .collect();

        if !text.is_empty() {
          self.events.push(egui::Event::Text(text));
        }

        OverlayTaken::Kept
      }
      PlatformEventKind::MouseMoved { position, .. } => {
        // Motion that names no place leaves egui's pointer where it was.
        if let Some(pointer) = position {
          self
            .events
            .push(egui::Event::PointerMoved(view.to_points(pointer.x, pointer.y)));
        }

        OverlayTaken::Kept
      }
      PlatformEventKind::MouseButton { button, is_down, x, y } => {
        let button: egui::PointerButton = match button {
          PlatformMouseButton::Left => egui::PointerButton::Primary,
          PlatformMouseButton::Right => egui::PointerButton::Secondary,
          PlatformMouseButton::Middle => egui::PointerButton::Middle,
          PlatformMouseButton::Back => egui::PointerButton::Extra1,
          PlatformMouseButton::Forward => egui::PointerButton::Extra2,
        };

        self.events.push(egui::Event::PointerButton {
          pos: view.to_points(*x, *y),
          button,
          pressed: *is_down,
          modifiers: self.get_modifiers(),
        });

        OverlayTaken::Kept
      }
      PlatformEventKind::MouseWheel { dx, dy } => {
        self.events.push(egui::Event::MouseWheel {
          unit: egui::MouseWheelUnit::Line,
          delta: egui::vec2(*dx, *dy),
          phase: egui::TouchPhase::Move,
          source: egui::MouseWheelSource::Wheel,
          modifiers: self.get_modifiers(),
        });

        OverlayTaken::Kept
      }
      _ => OverlayTaken::Passed,
    }
  }

  /// Takes the events for a build, in order.
  pub(crate) fn take_events(&mut self) -> Vec<egui::Event> {
    std::mem::take(&mut self.events)
  }

  /// Takes whether a copy was asked since the last build.
  pub(crate) fn take_copy_asked(&mut self) -> bool {
    std::mem::take(&mut self.is_copy_asked)
  }

  /// Takes whether a paste was asked, for the game to read the clipboard and call `paste`.
  pub(crate) fn take_paste_asked(&mut self) -> bool {
    std::mem::take(&mut self.is_paste_asked)
  }

  /// Pastes `text` into the focused field on the next build.
  pub(crate) fn paste(&mut self, text: String) {
    self.events.push(egui::Event::Paste(text));
  }

  /// Returns the modifiers of the held keys.
  pub(crate) fn get_modifiers(&self) -> egui::Modifiers {
    self
      .held
      .iter()
      .filter_map(|scancode| OverlayKeys::get_modifier(*scancode))
      .fold(egui::Modifiers::NONE, |modifiers, modifier| modifiers | modifier)
  }

  /// Maps Control with C, X or V to egui clipboard actions: copy and cut become egui events; paste is asked of the
  /// game, which reads the clipboard only then (`paste`). Copies are noted too, so a copy with nothing selected is
  /// answered (`OverlayCopy::Unselected`).
  fn take_clipboard_key(&mut self, key: egui::Key) {
    match key {
      egui::Key::C => {
        self.events.push(egui::Event::Copy);
        self.is_copy_asked = true;
      }
      egui::Key::X => self.events.push(egui::Event::Cut),
      egui::Key::V => self.is_paste_asked = true,
      _ => {}
    }
  }

  /// Tracks held modifiers; focus loss releases all, since their releases never arrive.
  fn follow_modifiers(&mut self, kind: &PlatformEventKind) {
    match kind {
      PlatformEventKind::Key { scancode, is_down, .. } if OverlayKeys::get_modifier(*scancode).is_some() => {
        if *is_down {
          self.held.insert(*scancode);
        } else {
          self.held.remove(scancode);
        }
      }
      PlatformEventKind::Focused { is_focused: false } => self.held.clear(),
      _ => {}
    }
  }
}
