// Auto-generated rust bindings. Do not edit it manually.

/** Value a choice setting takes, with its explanation. */
export type SettingChoice = {
  /** Value as it serializes. */
  value: string;
  /** Explanation of the value, its variant's doc comment. */
  about: string;
};

/** Description of one setting. */
export type SettingField = {
  /** Explanation of the setting, its field's doc comment; empty where a type is described without a field. */
  about: string;
  /** Meaning of an unset value, such as `no limit`; `None` when the setting is always set. */
  none: string | null;
  /** Whether it is a tunable, chosen by the level's look, the weather or development and left out of a player's menu. */
  isTuning: boolean;
} & SettingKind;

/** Every `kind` the `SettingKind` union is told apart by, so a switch or a comparison names one. */
export enum ESettingKind {
  /** On or off. */
  FLAG = "flag",
  /** A number between bounds. */
  NUMBER = "number",
  /** One of `values`. */
  CHOICE = "choice",
  /** One of the values a host lists at run time under the name `list`, such as the machine's GPUs or the key names. */
  SUPPLIED = "supplied",
  /**
   * A list of `least` to `most` numbers, each between bounds; the two are equal for a fixed count, such as a colour's
   * channels.
   */
  LIST = "list",
}

/** Kind of value a setting takes. */
export type SettingKind =
  /** On or off. */
  | ({ kind: "flag" } & { least?: never; list?: never; max?: never; min?: never; most?: never; values?: never })
  /** A number between bounds. */
  | ({
      kind: "number";
    } & SettingNumber)
  /** One of `values`. */
  | ({ kind: "choice"; values: Array<SettingChoice> } & {
      least?: never;
      list?: never;
      max?: never;
      min?: never;
      most?: never;
    })
  /** One of the values a host lists at run time under the name `list`, such as the machine's GPUs or the key names. */
  | ({ kind: "supplied"; list: string } & { least?: never; max?: never; min?: never; most?: never; values?: never })
  /**
   * A list of `least` to `most` numbers, each between bounds; the two are equal for a fixed count, such as a colour's
   * channels.
   */
  | ({
      kind: "list";
      /** Lower bound of each number. */
      min: number | null;
      /** Upper bound of each number. */
      max: number | null;
      /** Fewest numbers in the list. */
      least: number;
      /** Most numbers in the list. */
      most: number;
    } & { list?: never; values?: never });

/** Node of a settings description: one setting, or a group of nodes by serialized name. */
export type SettingNode = SettingField | { [key in string]: SettingNode };

/**
 * Number between bounds. Renderer settings take the bounds of the engine's console (`xrRender_console.cpp`) where the
 * engine has the setting.
 */
export type SettingNumber = {
  min: number | null;
  max: number | null;
  /** Whether it takes whole numbers only, as the engine's `CCC_Integer` does. */
  isInteger: boolean;
  /**
   * Recommended range within the bounds, which holds the Base and Enhanced values: below it the effect shows
   * artefacts, above it it costs more for little visible gain. `None` when not rated.
   */
  recommended: [number | null, number | null] | null;
  /** Value above which results were measured to look the same and only cost more; `None` when not measured. */
  wastedAbove: number | null;
};
