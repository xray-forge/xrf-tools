import { Nullable, Optional } from "@xrf/types";

import { IKeybindCommand } from "@/core/commands";

import { IKeyChord, isSuppressedInTextEntry, matchesChord, parseChord, toChordKey } from "./chord";

/**
 * Chord bound to a command.
 */
export interface IKeybinding {
  readonly chord: IKeyChord;
  readonly command: IKeybindCommand;
}

/**
 * Bindings reachable from the current screen.
 */
export interface IKeymap {
  /** Bindings that fire regardless of focus. */
  readonly anywhere: ReadonlyArray<IKeybinding>;
  /** Bindings suppressed in a text field: bare printable chords, and those the webview handles there itself. */
  readonly outsideTextEntry: ReadonlyArray<IKeybinding>;
}

/**
 * Chord claimed by several commands of a reachable set.
 */
export interface IChordConflict {
  /** Canonical chord. */
  readonly chord: string;
  readonly commandIds: ReadonlyArray<string>;
}

/**
 * Builds the keymap a dispatcher searches.
 *
 * @param commands - Commands reachable right now.
 * @param getChords - Resolves a command's effective chords, overrides included.
 * @returns The keymap, split by whether text entry suppresses a binding.
 */
export function buildKeymap(
  commands: ReadonlyArray<IKeybindCommand>,
  getChords: (command: IKeybindCommand) => ReadonlyArray<string>
): IKeymap {
  const anywhere: Array<IKeybinding> = [];
  const outsideTextEntry: Array<IKeybinding> = [];
  const claimedChords: Map<string, Set<string>> = new Map();

  for (const command of commands) {
    for (const authored of getChords(command)) {
      const chord: IKeyChord = parseChord(authored);
      const canonical: string = toChordKey(chord);
      // Keyed by command id, so a command listed both by its tool and by a shared set binds once.
      const claimed: Set<string> = claimedChords.get(command.id) ?? new Set();

      if (claimed.has(canonical)) {
        continue;
      }

      claimed.add(canonical);
      claimedChords.set(command.id, claimed);
      (command.isNativeInText || isSuppressedInTextEntry(chord) ? outsideTextEntry : anywhere).push({ chord, command });
    }
  }

  return { anywhere, outsideTextEntry };
}

/**
 * Finds the command a key event invokes.
 *
 * @param keymap - Bindings reachable right now.
 * @param event - Key event being dispatched.
 * @param isTextEntry - Whether a text field has the focus.
 * @returns The command to run, or null.
 */
export function resolveKeybinding(
  keymap: IKeymap,
  event: KeyboardEvent,
  isTextEntry: boolean
): Nullable<IKeybindCommand> {
  // Searched without concatenating the lists, because this runs on every key press.
  const matched: Nullable<IKeybindCommand> = findBoundCommand(keymap.anywhere, event);

  if (matched || isTextEntry) {
    return matched;
  }

  return findBoundCommand(keymap.outsideTextEntry, event);
}

/**
 * Finds the first binding whose chord matches an event.
 *
 * @param bindings - Bindings to search.
 * @param event - Key event being dispatched.
 * @returns The bound command, or null.
 */
function findBoundCommand(bindings: ReadonlyArray<IKeybinding>, event: KeyboardEvent): Nullable<IKeybindCommand> {
  for (const binding of bindings) {
    if (matchesChord(event, binding.chord)) {
      return binding.command;
    }
  }

  return null;
}

/**
 * Finds chords claimed by more than one command of a set.
 *
 * @param commands - Commands reachable together.
 * @returns One entry per contested chord, in canonical spelling.
 */
export function findChordConflicts(commands: ReadonlyArray<IKeybindCommand>): Array<IChordConflict> {
  const byChord: Map<string, Set<string>> = new Map();

  for (const command of commands) {
    for (const authored of command.chords) {
      const chord: string = toChordKey(parseChord(authored));
      const owners: Optional<Set<string>> = byChord.get(chord);

      if (owners) {
        owners.add(command.id);
      } else {
        byChord.set(chord, new Set([command.id]));
      }
    }
  }

  return [...byChord.entries()]
    .filter(([, owners]: [string, Set<string>]) => owners.size > 1)
    .map(([chord, owners]: [string, Set<string>]) => ({ chord, commandIds: [...owners] }));
}
