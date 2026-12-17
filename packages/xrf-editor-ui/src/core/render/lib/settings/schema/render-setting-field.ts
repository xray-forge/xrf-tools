import { ESettingKind, SettingField } from "@xrf/ipc/types/xrf-setting-schema";
import { clamp } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { TSettled } from "@/core/render/lib/settings/schema/render-settled";

/** Any one setting's field, as the renderer's contract describes it beside the setting. */
export type TRenderSettingField = Exclude<TSettled<SettingField>, { kind: "number" }> | IRenderNumberField;

/** A setting on or off. */
export type IRenderFlagField = Extract<TRenderSettingField, { kind: "flag" }>;

/** A number the engine takes between bounds, clamped to them, with the range xrf recommends and past which it wastes. */
export type IRenderNumberField = Omit<Extract<TSettled<SettingField>, { kind: "number" }>, "wastedAbove"> & {
  // Absent where nothing was measured to waste, which settling reads as a float lost on the way.
  readonly wastedAbove: Nullable<number>;
};

/** One of a set of values. */
export type IRenderChoiceField<T extends string> = Omit<Extract<TRenderSettingField, { kind: "choice" }>, "values"> & {
  readonly values: ReadonlyArray<T>;
};

/** A list of numbers, each between bounds, from the fewest to the most it holds. */
export type IRenderListField = Extract<TRenderSettingField, { kind: "list" }>;

/**
 * @param node - A schema's node.
 * @returns Whether it is one setting's field, rather than a group of them.
 */
export function isRenderSettingField(node: object): node is TRenderSettingField {
  return "kind" in node && Object.values(ESettingKind).includes((node as TRenderSettingField).kind as ESettingKind);
}

/**
 * @param field - What a setting takes.
 * @param stored - What was stored for it.
 * @returns The value it takes from that, clamped where it is a number out of bounds; undefined for none it takes, a
 *   list taken only whole: as many as it holds, each positive or within its bounds. A supplied choice takes any word,
 *   as only its host knows the values it lists.
 */
export function toRenderSettingValue(field: TRenderSettingField, stored: unknown): unknown {
  switch (field.kind) {
    case ESettingKind.FLAG:
      return typeof stored === "boolean" ? stored : undefined;

    case ESettingKind.NUMBER:
      return typeof stored === "number" && Number.isFinite(stored) ? toBounded(field, stored) : undefined;

    case ESettingKind.CHOICE:
      return field.values.find((value: string) => value === stored);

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
 * @param field - What a setting takes.
 * @param a - One value of it.
 * @param b - Another.
 * @returns Whether the two are the same setting: a list number for number.
 */
export function isSameRenderSetting(field: TRenderSettingField, a: unknown, b: unknown): boolean {
  return field.kind === ESettingKind.LIST
    ? (a as ReadonlyArray<number>).join() === (b as ReadonlyArray<number>).join()
    : a === b;
}

function toBounded(field: IRenderNumberField, value: number): number {
  const bounded: number = clamp(value, field.min, field.max);

  return field.isInteger ? Math.round(bounded) : bounded;
}
