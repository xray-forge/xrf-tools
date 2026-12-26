import { listRenderNumberFieldPaths, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";
import { IRenderNumberField } from "@/core/render/lib/settings/schema/render-setting-field";

/**
 * Slider bounds and step of a number setting, with its path among the settings and the schema's rating of the range.
 */
export interface IRenderLimits {
  min: number;
  max: number;
  step: number;
  referencePath?: TRenderFeaturePath;
  recommended?: readonly [number, number];
  wastedAbove?: number;
}

/**
 * Path of every number field among the feature settings.
 */
const FIELD_PATHS: Map<IRenderNumberField, TRenderFeaturePath> = listRenderNumberFieldPaths(RENDER_FEATURE_SCHEMA);

/**
 * Returns the slider limits of a number field.
 *
 * @param field - Schema field of the setting.
 * @param step - Slider step.
 * @param paths - Path of each field, among the feature settings by default.
 */
export function toRenderLimits(
  field: IRenderNumberField,
  step: number,
  paths: ReadonlyMap<IRenderNumberField, TRenderFeaturePath> = FIELD_PATHS
): IRenderLimits {
  return {
    max: field.max,
    min: field.min,
    recommended: field.recommended ?? undefined,
    referencePath: paths.get(field),
    step,
    wastedAbove: field.wastedAbove ?? undefined,
  };
}
