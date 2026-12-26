import { WorldInputButtons } from "@xrf/ipc/types/xrf-world";

/**
 * No button held.
 */
export const NO_POINTER_BUTTONS: WorldInputButtons = { auxiliary: false, main: false, secondary: false };

/**
 * Converts `PointerEvent.buttons` to the buttons a drag reports.
 *
 * @param buttons - Bit mask: 1 the main button, 2 the secondary, 4 the auxiliary.
 */
export function toPointerButtons(buttons: number): WorldInputButtons {
  return { auxiliary: (buttons & 4) !== 0, main: (buttons & 1) !== 0, secondary: (buttons & 2) !== 0 };
}

/**
 * Returns the buttons held after one goes down or up.
 *
 * @param buttons - Buttons held before.
 * @param button - `PointerEvent.button`: 0 the main, 1 the auxiliary, 2 the secondary; any other changes nothing.
 */
export function togglePointerButton(buttons: WorldInputButtons, button: number): WorldInputButtons {
  switch (button) {
    case 0:
      return { ...buttons, main: !buttons.main };

    case 1:
      return { ...buttons, auxiliary: !buttons.auxiliary };

    case 2:
      return { ...buttons, secondary: !buttons.secondary };

    default:
      return buttons;
  }
}

/**
 * Returns whether two sets hold the same buttons.
 */
export function isSamePointerButtons(first: WorldInputButtons, second: WorldInputButtons): boolean {
  return first.main === second.main && first.secondary === second.secondary && first.auxiliary === second.auxiliary;
}

/**
 * Returns whether no button is held.
 */
export function isNoPointerButton(buttons: WorldInputButtons): boolean {
  return isSamePointerButtons(buttons, NO_POINTER_BUTTONS);
}

/**
 * Returns whether the main button is held and no other.
 */
export function isMainPointerButtonOnly(buttons: WorldInputButtons): boolean {
  return buttons.main && !buttons.secondary && !buttons.auxiliary;
}

/**
 * Returns whether the secondary button is held and no other.
 */
export function isSecondaryPointerButtonOnly(buttons: WorldInputButtons): boolean {
  return buttons.secondary && !buttons.main && !buttons.auxiliary;
}
