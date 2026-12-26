import {
  IRenderChoiceField,
  IRenderFlagField,
  IRenderListField,
  IRenderNumberField,
} from "@/core/render/lib/settings/schema/render-setting-field";

/**
 * Schema of a settings type: a field for a value, or a schema by key for a group.
 */
export type TRenderSettingSchema<T> = [T] extends [boolean]
  ? IRenderFlagField
  : [T] extends [number]
    ? IRenderNumberField
    : [T] extends [ReadonlyArray<number>]
      ? IRenderListField
      : [T] extends [string]
        ? IRenderChoiceField<T>
        : { readonly [K in keyof T]-?: TRenderSettingSchema<T[K]> };
