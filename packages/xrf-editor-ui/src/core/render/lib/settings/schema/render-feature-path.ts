import { ESettingKind } from "@xrf/ipc/types/xrf-setting-schema";
import { Nullable } from "@xrf/types";

import { IRenderNumberField, isRenderSettingField } from "@/core/render/lib/settings/schema/render-setting-field";

/**
 * Keys that lead to a setting among the feature settings, such as `["reflections", "steps"]`.
 */
export type TRenderFeaturePath = ReadonlyArray<string>;

/**
 * Maps each number field under a schema node to its path.
 *
 * @param schema - Schema node, such as the whole schema of the feature settings.
 */
export function listRenderNumberFieldPaths(
  schema: object,
  path: TRenderFeaturePath = [],
  found: Map<IRenderNumberField, TRenderFeaturePath> = new Map()
): Map<IRenderNumberField, TRenderFeaturePath> {
  if (isRenderSettingField(schema)) {
    if (schema.kind === ESettingKind.NUMBER) {
      found.set(schema, path);
    }

    return found;
  }

  for (const [key, child] of Object.entries(schema)) {
    if (typeof child === "object" && child !== null) {
      listRenderNumberFieldPaths(child, [...path, key], found);
    }
  }

  return found;
}

/**
 * Returns the number at a path, or null when there is none.
 *
 * @param settings - Feature settings, or any part of them.
 * @param path - Path within `settings`.
 */
export function readRenderFeatureNumber(settings: object, path: TRenderFeaturePath): Nullable<number> {
  let node: unknown = settings;

  for (const key of path) {
    node = typeof node === "object" && node !== null ? (node as Record<string, unknown>)[key] : undefined;
  }

  return typeof node === "number" && Number.isFinite(node) ? node : null;
}
