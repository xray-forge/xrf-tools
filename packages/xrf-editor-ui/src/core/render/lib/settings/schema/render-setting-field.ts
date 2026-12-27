import { ESettingKind, SettingChoice, SettingField } from "@xrf/ipc/types/xrf-setting-schema";
import { clamp } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { TSettled } from "@/core/render/lib/settings/schema/render-settled";

/**
 * Field of any setting, as the renderer's contract describes it.
 */
export type TRenderSettingField = Exclude<TSettled<SettingField>, { kind: "number" }> | IRenderNumberField;

/**
 * Field of a boolean setting.
 */
export type IRenderFlagField = Extract<TRenderSettingField, { kind: "flag" }>;

/**
 * Field of a number clamped to its bounds, with the range xrf recommends and the value past which it wastes.
 */
export type IRenderNumberField = Omit<Extract<TSettled<SettingField>, { kind: "number" }>, "wastedAbove"> & {
  // Null when nothing was measured to waste, a case `TSettled` removes.
  readonly wastedAbove: Nullable<number>;
};

/**
 * Field of a setting with a fixed set of values.
 */
export type IRenderChoiceField<T extends string> = Omit<Extract<TRenderSettingField, { kind: "choice" }>, "values"> & {
  readonly values: ReadonlyArray<{ readonly value: T; readonly about: string }>;
};

/**
 * Field of a list of numbers, with bounds on its length and on each number.
 */
export type IRenderListField = Extract<TRenderSettingField, { kind: "list" }>;

/**
 * Returns whether a schema node is a setting's field rather than a group.
 */
export function isRenderSettingField(node: object): node is TRenderSettingField {
  return "kind" in node && Object.values(ESettingKind).includes((node as TRenderSettingField).kind as ESettingKind);
}

/**
 * Explains a setting as the contract does.
 */
export function explainRenderSetting(field: TRenderSettingField): string {
  return toPlainText(field.about);
}

/**
 * Explains a value of a choice as the contract does; empty for a value the choice does not take.
 */
export function explainRenderChoice<T extends string>(field: IRenderChoiceField<T>, value: T): string {
  return toPlainText(field.values.find((choice: { value: T }) => choice.value === value)?.about ?? "");
}

/**
 * Returns the value a setting takes from a stored one.
 *
 * A number is clamped to its bounds. A list is taken only whole: its length must fit, and each number must be positive
 * or within its bounds. A supplied choice takes any string, since only its host knows the values.
 *
 * @param field - Field of the setting.
 * @param stored - Stored value.
 * @returns The value, or undefined when the stored one is not valid.
 */
export function toRenderSettingValue(field: TRenderSettingField, stored: unknown): unknown {
  switch (field.kind) {
    case ESettingKind.FLAG:
      return typeof stored === "boolean" ? stored : undefined;

    case ESettingKind.NUMBER:
      return typeof stored === "number" && Number.isFinite(stored) ? toBounded(field, stored) : undefined;

    case ESettingKind.CHOICE:
      return field.values.find((choice: SettingChoice) => choice.value === stored)?.value;

    case ESettingKind.SUPPLIED:
      return typeof stored === "string" ? stored : undefined;

    case ESettingKind.LIST:
      return Array.isArray(stored) &&
        stored.length >= field.least &&
        stored.length <= field.most &&
        stored.every(
          (value: unknown) => typeof value === "number" && Number.isFinite(value) && (value > 0 || value >= field.min)
        )
        ? stored.map((value: number) => clamp(value, field.min, field.max))
        : undefined;
  }
}

/**
 * Returns whether two values of a setting are the same; lists compare number by number.
 */
export function isSameRenderSetting(field: TRenderSettingField, a: unknown, b: unknown): boolean {
  return field.kind === ESettingKind.LIST
    ? (a as ReadonlyArray<number>).join() === (b as ReadonlyArray<number>).join()
    : a === b;
}

/**
 * Removes the Markdown marks around code, such as a console command's name.
 */
function toPlainText(about: string): string {
  return about.replaceAll("`", "");
}

function toBounded(field: IRenderNumberField, value: number): number {
  const bounded: number = clamp(value, field.min, field.max);

  return field.isInteger ? Math.round(bounded) : bounded;
}
