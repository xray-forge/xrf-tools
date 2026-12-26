import { Maybe } from "@xrf/types";

/**
 * Input types without text, where a plain character is a shortcut rather than typing.
 */
const NON_TEXT_INPUT_TYPES: ReadonlySet<string> = new Set([
  "button",
  "checkbox",
  "color",
  "file",
  "image",
  "radio",
  "range",
  "reset",
  "submit",
]);

/**
 * Returns whether an event target is a field where the user types text.
 */
export function isTextEntryTarget(target: Maybe<EventTarget>): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }

  if (target.isContentEditable || target instanceof HTMLTextAreaElement) {
    return true;
  }

  return target instanceof HTMLInputElement && !NON_TEXT_INPUT_TYPES.has(target.type);
}
