import { ESettingKind } from "@xrf/ipc/types/xrf-setting-schema";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits } from "@/core/render/lib/features/render-limits";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import {
  explainRenderChoice,
  explainRenderSetting,
  isRenderSettingField,
  TRenderSettingField,
} from "@/core/render/lib/settings/schema/render-setting-field";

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
  /**
   * Sentence after the schema's explanation, for what only the editor knows; a function when it depends on the group or
   * another feature.
   */
  note?: string | ((group: G, features: IRenderFeatureSettings) => string | undefined);
  /** Whether a popover entry also shows the explanation under its row, a choice's that of the chosen value. */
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
  /** Whether a popover stacks the values, for names too long to share a row. */
  isStacked?: boolean;
  /** Whether a value's explanation follows the setting's, for values that say a size but not of what. */
  isSize?: boolean;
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
 * Control declarations of a group's settings.
 */
export type TRenderSettingDeclarations<G> = { readonly [K in keyof G]: TRenderSetting<G, G[K]> };

/**
 * Setting's schema beside its declaration.
 */
interface IRenderSettingSchema {
  /** Field that explains the setting; undefined for a group of settings, whose members have their own. */
  field?: TRenderSettingField;
}

/**
 * Controls of a group's settings, which both the settings' rows and a popover's entries draw.
 */
export type TRenderSettings<G> = { readonly [K in keyof G]: TRenderSetting<G, G[K]> & IRenderSettingSchema };

/**
 * Joins the declarations of a group's settings with the schema that explains them.
 *
 * @param schema - Schema of the group, or a wider one that holds its settings.
 * @param declarations - Control declaration of each setting.
 */
export function toRenderSettings<G>(
  schema: { readonly [K in keyof NoInfer<G>]: object },
  declarations: TRenderSettingDeclarations<NoInfer<G>>
): TRenderSettings<G> {
  const settings: Partial<Record<keyof G, unknown>> = {};

  for (const key of Object.keys(declarations) as Array<keyof G>) {
    const node: object = schema[key];

    settings[key] = { ...declarations[key], field: isRenderSettingField(node) ? node : undefined };
  }

  return settings as TRenderSettings<G>;
}

/**
 * Describes what a setting does, with the declaration's note; undefined for a group of settings without one.
 */
export function describeRenderSetting<G>(
  setting: IRenderSettingText<G> & IRenderSettingSchema,
  group: G,
  features: IRenderFeatureSettings
): string | undefined {
  return joinTexts(setting.field && explainRenderSetting(setting.field), toNote(setting, group, features));
}

/**
 * Describes what the chosen value of a choice does, after the setting itself for a size, with the declaration's note.
 */
export function describeRenderSettingChoice<G>(
  setting: IRenderSettingText<G> & IRenderSettingSchema & Pick<IRenderChoiceSetting<G, string>, "isSize">,
  value: string,
  group: G,
  features: IRenderFeatureSettings
): string | undefined {
  return joinTexts(
    setting.isSize && setting.field ? explainRenderSetting(setting.field) : undefined,
    setting.field?.kind === ESettingKind.CHOICE ? explainRenderChoice(setting.field, value) : undefined,
    toNote(setting, group, features)
  );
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

/**
 * Returns the declaration's note with the given values, or undefined when it has none.
 */
function toNote<G>(setting: IRenderSettingText<G>, group: G, features: IRenderFeatureSettings): string | undefined {
  return typeof setting.note === "function" ? setting.note(group, features) : setting.note;
}

/**
 * Joins the texts given with a space, or returns undefined when there are none.
 */
function joinTexts(...texts: ReadonlyArray<string | undefined>): string | undefined {
  return texts.filter(Boolean).join(" ") || undefined;
}
