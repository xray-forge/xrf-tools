// Auto-generated rust bindings. Do not edit it manually.

/** Every `kind` the `SettingField` union is told apart by, so a switch or a comparison names one. */
export enum ESettingField {
  /** On or off. */
  FLAG = "flag",
  /** A number between bounds. */
  NUMBER = "number",
  /** One of a set of values, as each serializes. */
  CHOICE = "choice",
  /**
   * A list of positive numbers, each between bounds, as many as the most given: the sun's cascades' widths, a rate
   * for each cascade.
   */
  LIST = "list",
}

/** What one of the settings takes, which an editor of them offers and holds a stored value to. */
export type SettingField =
  /** On or off. */
  | ({ kind: "flag" } & { max?: never; min?: never; most?: never; values?: never })
  /** A number between bounds. */
  | ({
      kind: "number";
    } & SettingNumber)
  /** One of a set of values, as each serializes. */
  | ({ kind: "choice"; values: Array<string> } & { max?: never; min?: never; most?: never })
  /**
   * A list of positive numbers, each between bounds, as many as the most given: the sun's cascades' widths, a rate
   * for each cascade.
   */
  | ({
      kind: "list";
      /** The least each number may be. */
      min: number | null;
      /** The most each number may be. */
      max: number | null;
      /** The most numbers the list holds. */
      most: number;
    } & { values?: never });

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
  /** Whether it may be none, unset, which no bound holds (an `Option` of a number). */
  isOptional: boolean;
  /**
   * The range xrf recommends within the bounds, Base's and Enhanced's values within it: below it the effect shows
   * misses or artefacts, past it it costs more for little visible gain; none where it is not rated.
   */
  recommended: [number | null, number | null] | null;
  /** The value past which a higher one was measured to look the same and only cost more; none where it was not. */
  wastedAbove: number | null;
};
