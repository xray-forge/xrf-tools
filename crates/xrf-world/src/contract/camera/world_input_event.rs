use serde::{Deserialize, Serialize};

use crate::contract::camera::world_drag_end_reason::WorldDragEndReason;
use crate::contract::camera::world_input_buttons::WorldInputButtons;
use crate::contract::camera::world_input_modifiers::WorldInputModifiers;

/// User input over a viewport: drags, already separated from clicks, hover, wheel and keys.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum WorldInputEvent {
  /// A drag began: the main button alone after travelling past a click, any other as soon as it went down.
  DragStart {
    buttons: WorldInputButtons,
    modifiers: WorldInputModifiers,
  },
  /// The held buttons changed during a drag, with at least one still held.
  DragButtons { buttons: WorldInputButtons },
  /// Movement since the last move, in CSS pixels, or in the mouse's own counts while the pointer is locked.
  DragMove { dx: f32, dy: f32 },
  /// The drag ended, by releasing its last button or by an interruption.
  DragEnd { reason: WorldDragEndReason },
  /// Pointer position while nothing drags, in CSS pixels from the viewport element's top left corner.
  Hover { x: f32, y: f32 },
  /// The wheel turned, in `WheelEvent` units.
  Wheel {
    delta_x: f32,
    delta_y: f32,
    delta_mode: u32,
  },
  /// A key went down; `code` is `KeyboardEvent.code`, the physical key, so it does not depend on the keyboard layout.
  KeyDown { code: String },
  /// A key went up.
  KeyUp { code: String },
  /// The secondary button was released without dragging; the page suppresses its own menu.
  ContextMenu,
  /// Every held key and button is released: the viewport lost focus, or lost the pointer lock along with its key-ups.
  ReleaseAll,
}
