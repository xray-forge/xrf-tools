import { isRecord } from "@xrf/types";

import {
  isRenderSettingField,
  isSameRenderSetting,
  toRenderSettingValue,
  TRenderSettingField,
} from "@/core/render/lib/settings/schema/render-setting-field";

/**
 * Node of a schema: a setting's field, or a group of nodes by key.
 */
export type TRenderSettingNode = TRenderSettingField | { readonly [key: string]: TRenderSettingNode };

/**
 * Values of a group by key, for settings or their overrides.
 */
type TValues = Record<string, unknown>;

/**
 * Reads the values a schema node takes from stored ones, with numbers clamped to their bounds.
 *
 * @param node - Schema node.
 * @param stored - Parsed stored value.
 * @returns The values, or undefined when none are valid.
 */
export function parseRenderSettings(node: TRenderSettingNode, stored: unknown): unknown {
  if (isRenderSettingField(node)) {
    return toRenderSettingValue(node, stored);
  }

  const source: TValues = isRecord(stored) ? stored : {};

  return toGroup(node, (key: string, child: TRenderSettingNode) => parseRenderSettings(child, source[key]));
}

/**
 * Returns every value of a schema node with the overrides applied.
 *
 * @param node - Schema node.
 * @param base - Value of every setting.
 * @param overrides - Overrides, as `parseRenderSettings` returns them.
 */
export function resolveRenderSettings(node: TRenderSettingNode, base: unknown, overrides: unknown): unknown {
  if (isRenderSettingField(node)) {
    return overrides ?? base;
  }

  const [from, over] = [base as TValues, isRecord(overrides) ? overrides : {}];

  return (
    toGroup(node, (key: string, child: TRenderSettingNode) => resolveRenderSettings(child, from[key], over[key])) ?? {}
  );
}

/**
 * Returns whether two full sets of a schema node's values are the same, setting by setting.
 */
export function isSameRenderSettings(node: TRenderSettingNode, a: unknown, b: unknown): boolean {
  if (isRenderSettingField(node)) {
    return isSameRenderSetting(node, a, b);
  }

  return Object.entries(node).every(([key, child]: [string, TRenderSettingNode]) =>
    isSameRenderSettings(child, (a as TValues)[key], (b as TValues)[key])
  );
}

/**
 * Merges two partial sets of a schema node's values, setting by setting.
 *
 * @param node - Schema node.
 * @param a - Values so far.
 * @param b - Changes, which replace the values of the same settings.
 * @returns The merged values, or undefined when both are empty.
 */
export function mergeRenderSettings(node: TRenderSettingNode, a: unknown, b: unknown): unknown {
  if (isRenderSettingField(node)) {
    return b ?? a;
  }

  const [first, second] = [isRecord(a) ? a : {}, isRecord(b) ? b : {}];

  return toGroup(node, (key: string, child: TRenderSettingNode) => mergeRenderSettings(child, first[key], second[key]));
}

/**
 * Builds a group from the value of each key, or returns undefined when none has one.
 */
function toGroup(
  node: { readonly [key: string]: TRenderSettingNode },
  toValue: (key: string, child: TRenderSettingNode) => unknown
): unknown {
  const group: TValues = {};

  for (const [key, child] of Object.entries(node)) {
    const value: unknown = toValue(key, child);

    if (value !== undefined) {
      group[key] = value;
    }
  }

  return Object.keys(group).length ? group : undefined;
}
