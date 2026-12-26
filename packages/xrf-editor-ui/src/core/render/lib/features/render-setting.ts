import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits } from "@/core/render/lib/features/render-limits";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Kind of control that draws a setting, in the settings and in a popover.
 */
export enum ERenderSettingControl {
  CHECKBOX = "checkbox",
  CHOICE = "choice",
  SLIDER = "slider",
  /** Custom control, which reads only the setting's texts and rule. */
  CUSTOM = "custom",
}

/**
 * Texts of a setting, and the rule that disables it.
 */
interface IRenderSettingText<G> {
  /** Label in the settings, and in a popover without an `entryLabel`. */
  label: string;
  /**
   * Label in a popover, when it differs: shorter under a section heading, or naming the feature in a popover that holds
   * several.
   */
  entryLabel?: string;
  /** Description under the settings row; a function when it depends on the group or another feature. */
  description?: string | ((group: G, features: IRenderFeatureSettings) => string);
  /** Whether a popover entry also shows the description under its row. */
  isEntryDescribed?: boolean;
  /** Returns whether the setting changes nothing with the given values, so it shows disabled. */
  isInert?: (group: G, features: IRenderFeatureSettings) => boolean;
}

/**
 * Boolean setting.
 */
export interface IRenderCheckboxSetting<G> extends IRenderSettingText<G> {
  control: ERenderSettingControl.CHECKBOX;
}

/**
 * Setting with a few named values.
 */
export interface IRenderChoiceSetting<G, T extends string> extends IRenderSettingText<G> {
  control: ERenderSettingControl.CHOICE;
  options: ReadonlyArray<IChoiceFormRowOption<T>>;
  /** Describes the chosen value, in place of `description`. */
  explain?: (value: T) => string;
  /** Whether a popover stacks the values, for names too long to share a row. */
  isStacked?: boolean;
}

/**
 * Number setting between bounds.
 */
export interface IRenderSliderSetting<G> extends IRenderSettingText<G> {
  control: ERenderSettingControl.SLIDER;
  limits: IRenderLimits;
  /** Formats the value with its unit, which no other text states. */
  format: (value: number) => string;
}

/**
 * Setting with a custom control, such as a cascade count that sets the widths.
 */
export interface IRenderCustomSetting<G> extends IRenderSettingText<G> {
  control: ERenderSettingControl.CUSTOM;
}

/**
 * Control declaration of one setting, by the type of its value.
 */
export type TRenderSetting<G, V> = [V] extends [boolean]
  ? IRenderCheckboxSetting<G> | IRenderCustomSetting<G>
  : [V] extends [number]
    ? IRenderSliderSetting<G> | IRenderCustomSetting<G>
    : [V] extends [string]
      ? IRenderChoiceSetting<G, V> | IRenderCustomSetting<G>
      : IRenderCustomSetting<G>;

/**
 * Control declarations of a group's settings, which both the settings' rows and a popover's entries draw.
 */
export type TRenderSettings<G> = { readonly [K in keyof G]: TRenderSetting<G, G[K]> };

/**
 * Returns the description of a setting with the given values, or undefined when it has none.
 */
export function describeRenderSetting<G>(
  setting: IRenderSettingText<G>,
  group: G,
  features: IRenderFeatureSettings
): string | undefined {
  return typeof setting.description === "function" ? setting.description(group, features) : setting.description;
}

/**
 * Returns whether a setting changes nothing with the given values, so it shows disabled.
 */
export function isRenderSettingInert<G>(
  setting: IRenderSettingText<G>,
  group: G,
  features: IRenderFeatureSettings
): boolean {
  return setting.isInert?.(group, features) ?? false;
}
