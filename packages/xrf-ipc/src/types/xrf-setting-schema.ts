// Auto-generated rust bindings. Do not edit it manually.

/**
 * One of the settings as an editor of them offers it: the kind of value it takes, what none means where it may be
 * unset, and whether it is a tunable rather than the player's.
 */
export type SettingField = {
  /** What none, the setting unset, means (`no limit`, `the first that starts`); none where it is always set. */
  none: string | null;
  /**
   * Whether it is a tunable that the level's look, the weather or development chooses: drawn and set like any other,
   * but left out of a player's menu.
   */
  isTuning: boolean;
} & SettingKind;

/** Every `kind` the `SettingKind` union is told apart by, so a switch or a comparison names one. */
export enum ESettingKind {
  /** On or off. */
  FLAG = "flag",
  /** A number between bounds. */
  NUMBER = "number",
  /** One of a set of values, as each serializes. */
  CHOICE = "choice",
  /**
   * One of the values a host lists at run time under `list`, as each serializes: the machine's GPUs, the key names,
   * which no description can know ahead.
   */
  SUPPLIED = "supplied",
  /**
   * A list of numbers, each between bounds, from the fewest to the most it holds: the sun's cascades' widths, a rate
   * for each cascade, or the three channels of a colour, which hold their count.
   */
  LIST = "list",
}

/** What kind of value one of the settings takes, which an editor of them offers and holds a stored value to. */
export type SettingKind =
  /** On or off. */
  | ({ kind: "flag" } & { least?: never; list?: never; max?: never; min?: never; most?: never; values?: never })
  /** A number between bounds. */
  | ({
      kind: "number";
    } & SettingNumber)
  /** One of a set of values, as each serializes. */
  | ({ kind: "choice"; values: Array<string> } & {
      least?: never;
      list?: never;
      max?: never;
      min?: never;
      most?: never;
    })
  /**
   * One of the values a host lists at run time under `list`, as each serializes: the machine's GPUs, the key names,
   * which no description can know ahead.
   */
  | ({ kind: "supplied"; list: string } & { least?: never; max?: never; min?: never; most?: never; values?: never })
  /**
   * A list of numbers, each between bounds, from the fewest to the most it holds: the sun's cascades' widths, a rate
   * for each cascade, or the three channels of a colour, which hold their count.
   */
  | ({
      kind: "list";
      /** The least each number may be. */
      min: number | null;
      /** The most each number may be. */
      max: number | null;
      /** The fewest numbers the list holds. */
      least: number;
      /** The most numbers the list holds. */
      most: number;
    } & { list?: never; values?: never });

/** One node of the settings' description: a setting's field, or a group of nodes by each one's serialized name. */
export type SettingNode = SettingField | { [key in string]: SettingNode };

/**
 * A number the settings take between bounds, held to them: for the renderer, the engine console's own where the engine
 * has the setting (`xrRender_console.cpp`), the renderer's where it does not.
 */
export type SettingNumber = {
  min: number | null;
  max: number | null;
  /** Whether it is whole, as an engine's `CCC_Integer` is. */
  isInteger: boolean;
  /**
   * The range xrf recommends within the bounds, Base's and Enhanced's values within it: below it the effect shows
   * misses or artefacts, past it it costs more for little visible gain; none where it is not rated.
   */
  recommended: [number | null, number | null] | null;
  /** The value past which a higher one was measured to look the same and only cost more; none where it was not. */
  wastedAbove: number | null;
};
