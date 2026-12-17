import { isRecord } from "@xrf/types";

import {
  isRenderSettingField,
  isSameRenderSetting,
  toRenderSettingValue,
  TRenderSettingField,
} from "@/core/render/lib/settings/schema/render-setting-field";

/** A node of a schema: one setting's field, or a group of nodes by key. */
export type TRenderSettingNode = TRenderSettingField | { readonly [key: string]: TRenderSettingNode };

/** A group of values by key, as a group of settings or of their overrides is. */
type TValues = Record<string, unknown>;

/**
 * @param node - A schema's node.
 * @param stored - What was stored for it, parsed from wherever it is kept.
 * @returns The values the node takes of that, each number held to its bounds; undefined for none.
 */
export function parseRenderSettings(node: TRenderSettingNode, stored: unknown): unknown {
  if (isRenderSettingField(node)) {
    return toRenderSettingValue(node, stored);
  }

  const source: TValues = isRecord(stored) ? stored : {};

  return toGroup(node, (key: string, child: TRenderSettingNode) => parseRenderSettings(child, source[key]));
}

/**
 * @param node - A schema's node.
 * @param base - Every value of it.
 * @param overrides - What was changed on top, as `parseRenderSettings` reads it.
 * @returns Every value, each change in place of what it changes.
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
 * @param node - A schema's node.
 * @param a - Every value of it.
 * @param b - The same from another source.
 * @returns Whether the two are the same setting by setting.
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
 * @param node - A schema's node.
 * @param a - Some values of it.
 * @param b - What changes among them.
 * @returns The two together, each change in place of what it changes; undefined for none.
 */
export function mergeRenderSettings(node: TRenderSettingNode, a: unknown, b: unknown): unknown {
  if (isRenderSettingField(node)) {
    return b ?? a;
  }

  const [first, second] = [isRecord(a) ? a : {}, isRecord(b) ? b : {}];

  return toGroup(node, (key: string, child: TRenderSettingNode) => mergeRenderSettings(child, first[key], second[key]));
}

/** A group's values, each its key's; undefined where none is defined. */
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
