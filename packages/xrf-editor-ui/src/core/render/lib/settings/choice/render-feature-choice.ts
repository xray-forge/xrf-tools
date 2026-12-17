import { isRecord } from "@xrf/types";

import { IRenderFeatureOverrides } from "@/core/render/lib/settings/choice/render-feature-overrides";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderPreset, RENDER_PRESETS } from "@/core/render/lib/settings/choice/render-preset";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";
import { isRenderSettingField } from "@/core/render/lib/settings/schema/render-setting-field";
import {
  isSameRenderSettings,
  mergeRenderSettings,
  parseRenderSettings,
  resolveRenderSettings,
  TRenderSettingNode,
} from "@/core/render/lib/settings/schema/render-setting-values";

/** A preset and what was changed on top of it, which is what a consumer stores. */
export interface IRenderFeatureChoice {
  preset: ERenderPreset;
  overrides: IRenderFeatureOverrides;
}

export const DEFAULT_RENDER_FEATURE_CHOICE: IRenderFeatureChoice = {
  overrides: {},
  preset: ERenderPreset.BASE,
};

/** A group of values by key, as a group of settings or of their overrides is. */
type TValues = Record<string, unknown>;

/**
 * The features a choice sets: the schema without its tunables, which the level's look and the weather choose, so no
 * stored choice holds one.
 */
const SCHEMA: TRenderSettingNode = withoutTunables(RENDER_FEATURE_SCHEMA as unknown as TRenderSettingNode) ?? {};

/** The feature groups a choice sets, each a settings view draws: every group but those only tunables fill. */
export const RENDER_FEATURE_CHOICE_GROUPS: ReadonlyArray<keyof IRenderFeatureSettings> = Object.keys(SCHEMA) as Array<
  keyof IRenderFeatureSettings
>;

/**
 * @param stored - What a consumer stored for its choice, parsed from wherever it keeps it.
 * @returns The choice, every value the features do not take dropped and every number held to its bounds; the default
 *   for nothing usable.
 */
export function toRenderFeatureChoice(stored: unknown): IRenderFeatureChoice {
  if (!isRecord(stored)) {
    return DEFAULT_RENDER_FEATURE_CHOICE;
  }

  return {
    overrides: (parseRenderSettings(SCHEMA, stored.overrides) ?? {}) as IRenderFeatureOverrides,
    preset:
      Object.values(ERenderPreset).find((preset: ERenderPreset) => preset === stored.preset) ??
      DEFAULT_RENDER_FEATURE_CHOICE.preset,
  };
}

/**
 * @param choice - A preset and what was changed on top of it.
 * @returns Every feature as the choice sets it.
 */
export function resolveRenderFeatures(choice: IRenderFeatureChoice): IRenderFeatureSettings {
  return resolveRenderSettings(SCHEMA, RENDER_PRESETS[choice.preset], choice.overrides) as IRenderFeatureSettings;
}

/**
 * @param choice - A preset and what was changed on top of it.
 * @returns Whether the features differ from the preset's, which a settings view shows as custom.
 */
export function isRenderFeatureChoiceCustom(choice: IRenderFeatureChoice): boolean {
  return !isSameRenderSettings(SCHEMA, resolveRenderFeatures(choice), RENDER_PRESETS[choice.preset]);
}

/**
 * @param features - Every feature as a choice resolves it.
 * @param preset - The preset that choice stands on.
 * @param group - One feature group.
 * @returns Whether that group differs from the preset's, which a settings view marks where the group is set.
 */
export function isRenderFeatureCustom(
  features: IRenderFeatureSettings,
  preset: ERenderPreset,
  group: keyof IRenderFeatureSettings
): boolean {
  return !isSameRenderFeature(group, features[group], RENDER_PRESETS[preset][group]);
}

/**
 * @returns Whether two sources draw a feature group alike, setting by setting as the schema compares them.
 */
export function isSameRenderFeature<K extends keyof IRenderFeatureSettings>(
  group: K,
  a: IRenderFeatureSettings[K],
  b: IRenderFeatureSettings[K]
): boolean {
  return isSameRenderSettings((SCHEMA as { readonly [key: string]: TRenderSettingNode })[group], a, b);
}

/**
 * @param overrides - What was changed on top of a preset.
 * @param changes - What changes now, setting by setting.
 * @returns The two together, each change in place of what it changes.
 */
export function mergeRenderFeatureOverrides(
  overrides: IRenderFeatureOverrides,
  changes: IRenderFeatureOverrides
): IRenderFeatureOverrides {
  return (mergeRenderSettings(SCHEMA, overrides, changes) ?? {}) as IRenderFeatureOverrides;
}

/**
 * @param sent - Settings as a consumer gave or stored them.
 * @param kept - What reading them against the schema kept of them.
 * @returns The dotted path of every setting given that was not kept as given: a key the schema does not know, or a
 *   value it does not take or bounds to another.
 */
export function listUnkeptRenderSettings(sent: unknown, kept: unknown): Array<string> {
  return listUnkept(sent, kept, "");
}

/** A node with every tunable taken out, or undefined where nothing else is left. */
function withoutTunables(node: TRenderSettingNode): TRenderSettingNode | undefined {
  if (isRenderSettingField(node)) {
    return node.isTuning ? undefined : node;
  }

  const group: Record<string, TRenderSettingNode> = {};

  for (const [key, child] of Object.entries(node)) {
    const kept: TRenderSettingNode | undefined = withoutTunables(child);

    if (kept !== undefined) {
      group[key] = kept;
    }
  }

  return Object.keys(group).length ? group : undefined;
}

function listUnkept(sent: unknown, kept: unknown, at: string): Array<string> {
  // Nothing given, which leaves the setting to what stands under it, is nothing lost.
  if (sent === undefined || sent === null) {
    return [];
  }

  if (isRecord(sent)) {
    const group: TValues = isRecord(kept) ? kept : {};

    return Object.entries(sent).flatMap(([key, value]: [string, unknown]) =>
      listUnkept(value, group[key], at ? `${at}.${key}` : key)
    );
  }

  return JSON.stringify(sent) === JSON.stringify(kept) ? [] : [at];
}
