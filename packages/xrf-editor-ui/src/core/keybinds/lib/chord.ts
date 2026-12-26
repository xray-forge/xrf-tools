import { XrfApplicationError } from "@xrf/errors";
import { Nullable, Optional } from "@xrf/types";

import { isApplePlatform } from "@/lib/env/platform";

/**
 * Platform modifier in a chord: Cmd on Apple platforms, Ctrl elsewhere.
 */
const MOD: string = "mod";

/**
 * Modifiers in canonical order, so two spellings of one chord compare equal.
 */
const MODIFIER_ORDER: ReadonlyArray<string> = [MOD, "ctrl", "meta", "alt", "shift"];

/**
 * Key tokens whose canonical spelling is not their own lowercase form.
 */
const NAMED_KEYS: ReadonlyMap<string, string> = new Map([
  ["arrowdown", "ArrowDown"],
  ["arrowleft", "ArrowLeft"],
  ["arrowright", "ArrowRight"],
  ["arrowup", "ArrowUp"],
  ["backspace", "Backspace"],
  ["delete", "Delete"],
  ["end", "End"],
  ["enter", "Enter"],
  ["escape", "Escape"],
  ["home", "Home"],
  ["insert", "Insert"],
  ["pagedown", "PageDown"],
  ["pageup", "PageUp"],
  ["space", " "],
  ["tab", "Tab"],
]);

/**
 * Labels of named keys whose canonical spelling is not readable.
 */
const KEY_LABELS: ReadonlyMap<string, string> = new Map([[" ", "Space"]]);

const FUNCTION_KEY_PATTERN: RegExp = /^f([1-9]|1[0-9]|2[0-4])$/;

/**
 * Letter outside plain `a` to `z`, such as Cyrillic `п`, Greek `π` or German `ö`, which is read by its key's position.
 *
 * A symbol such as `!` or AZERTY's `&` reads as itself.
 */
const NON_ASCII_LETTER_PATTERN: RegExp = /^(?![a-z])\p{L}$/u;

/**
 * `event.code` of a letter key, such as `KeyG`, which names its position regardless of the layout.
 */
const LETTER_CODE_PATTERN: RegExp = /^Key([A-Z])$/;

/**
 * Characters a US keyboard prints on its punctuation keys, by `event.code`.
 *
 * They keep `mod+,` reachable on a layout that prints a letter there, such as Ukrainian `б` on the comma's key.
 */
const PUNCTUATION_CODE_KEYS: ReadonlyMap<string, string> = new Map([
  ["Backquote", "`"],
  ["Backslash", "\\"],
  ["BracketLeft", "["],
  ["BracketRight", "]"],
  ["Comma", ","],
  ["Equal", "="],
  ["Minus", "-"],
  ["Period", "."],
  ["Quote", "'"],
  ["Semicolon", ";"],
  ["Slash", "/"],
]);

/**
 * Parsed chord with its spelling variations resolved.
 */
export interface IKeyChord {
  /** Expected `event.key`: a lowercase character or a canonical key name. */
  readonly key: string;
  readonly hasMod: boolean;
  readonly hasCtrl: boolean;
  readonly hasMeta: boolean;
  readonly hasAlt: boolean;
  readonly hasShift: boolean;
}

/**
 * Parses a chord such as `mod+shift+p`, `/` or `F1`.
 *
 * @param chord - Chord as written on a command declaration.
 * @returns The parsed chord.
 *
 * @throws {XrfApplicationError} When the chord does not name exactly one key.
 */
export function parseChord(chord: string): IKeyChord {
  const tokens: Array<string> = chord
    .split("+")
    .map((token: string) => token.trim().toLowerCase())
    .filter((token: string) => token.length > 0);

  if (tokens.length === 0) {
    throw new XrfApplicationError(`Chord '${chord}' names no key.`);
  }

  const modifiers: Set<string> = new Set();
  const keys: Array<string> = [];

  for (const token of tokens) {
    if (MODIFIER_ORDER.includes(token)) {
      modifiers.add(token);
    } else {
      keys.push(token);
    }
  }

  if (keys.length !== 1) {
    throw new XrfApplicationError(`Chord '${chord}' must name exactly one key, found ${keys.length}.`);
  }

  const [key] = keys;

  return {
    hasAlt: modifiers.has("alt"),
    hasCtrl: modifiers.has("ctrl"),
    hasMeta: modifiers.has("meta"),
    hasMod: modifiers.has(MOD),
    hasShift: modifiers.has("shift"),
    key: toCanonicalKey(key),
  };
}

/**
 * Converts a key token to the spelling `event.key` uses.
 *
 * @param key - Lowercase key token.
 * @returns The canonical key name.
 */
function toCanonicalKey(key: string): string {
  const named: Optional<string> = NAMED_KEYS.get(key);

  if (named) {
    return named;
  }

  return FUNCTION_KEY_PATTERN.test(key) ? key.toUpperCase() : key;
}

/**
 * Formats a chord as a canonical string, equal for equal chords.
 *
 * @param chord - Parsed chord.
 * @returns Its canonical form.
 */
export function toChordKey(chord: IKeyChord): string {
  const modifiers: Array<string> = MODIFIER_ORDER.filter((modifier: string) => {
    switch (modifier) {
      case MOD:
        return chord.hasMod;
      case "ctrl":
        return chord.hasCtrl;
      case "meta":
        return chord.hasMeta;
      case "alt":
        return chord.hasAlt;
      default:
        return chord.hasShift;
    }
  });

  return [...modifiers, chord.key].join("+");
}

/**
 * Formats a chord for display, with the platform's modifier names.
 *
 * @param chord - Parsed chord.
 * @returns A display string such as `Ctrl + Shift + P`.
 */
export function formatChord(chord: IKeyChord): string {
  const isApple: boolean = isApplePlatform();
  const parts: Array<string> = [];

  if (chord.hasMod) {
    parts.push(isApple ? "Cmd" : "Ctrl");
  }

  if (chord.hasCtrl) {
    parts.push("Ctrl");
  }

  if (chord.hasMeta) {
    parts.push(isApple ? "Cmd" : "Win");
  }

  if (chord.hasAlt) {
    parts.push(isApple ? "Option" : "Alt");
  }

  if (chord.hasShift) {
    parts.push("Shift");
  }

  const label: string = KEY_LABELS.get(chord.key) ?? chord.key;

  parts.push(label.length === 1 ? label.toUpperCase() : label);

  return parts.join(" + ");
}

/**
 * Returns whether a chord is suppressed while a text field has the focus.
 *
 * Only a bare printable character is, with or without Shift. A chord with another modifier, or a named key such as
 * `Escape` or `F1`, still fires.
 *
 * @param chord - Parsed chord.
 */
export function isSuppressedInTextEntry(chord: IKeyChord): boolean {
  const isModified: boolean = chord.hasMod || chord.hasCtrl || chord.hasMeta || chord.hasAlt;

  return !isModified && chord.key.length === 1;
}

/**
 * Returns whether a key event matches a chord, modifiers included.
 *
 * @param event - Keyboard event being dispatched.
 * @param chord - Parsed chord to test.
 */
export function matchesChord(event: KeyboardEvent, chord: IKeyChord): boolean {
  const isApple: boolean = isApplePlatform();
  const expectsCtrl: boolean = chord.hasCtrl || (chord.hasMod && !isApple);
  const expectsMeta: boolean = chord.hasMeta || (chord.hasMod && isApple);

  if (event.ctrlKey !== expectsCtrl || event.metaKey !== expectsMeta) {
    return false;
  }

  if (event.altKey !== chord.hasAlt || event.shiftKey !== chord.hasShift) {
    return false;
  }

  return toChordEventKey(event) === chord.key;
}

/**
 * Returns the key of an event as a chord spells it: a lowercase character or a canonical key name.
 */
function toChordEventKey(event: KeyboardEvent): string {
  if (event.key.length !== 1) {
    return event.key;
  }

  const character: string = event.key.toLowerCase();

  if (!NON_ASCII_LETTER_PATTERN.test(character)) {
    return character;
  }

  const letter: Nullable<RegExpExecArray> = LETTER_CODE_PATTERN.exec(event.code);

  return letter ? letter[1].toLowerCase() : (PUNCTUATION_CODE_KEYS.get(event.code) ?? character);
}
