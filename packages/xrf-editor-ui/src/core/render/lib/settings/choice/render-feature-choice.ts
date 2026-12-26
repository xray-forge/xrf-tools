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

/**
 * Stored choice of features: a preset and the changes on top of it.
 */
export interface IRenderFeatureChoice {
  preset: ERenderPreset;
  overrides: IRenderFeatureOverrides;
}

export const DEFAULT_RENDER_FEATURE_CHOICE: IRenderFeatureChoice = {
  overrides: {},
  preset: ERenderPreset.BASE,
};

/**
 * Values of a group by key, for settings or their overrides.
 */
type TValues = Record<string, unknown>;

/**
 * Schema of the features a choice sets.
 *
 * It has no tunables, which the level's look and the weather set.
 */
const SCHEMA: TRenderSettingNode = withoutTunables(RENDER_FEATURE_SCHEMA as unknown as TRenderSettingNode) ?? {};

/**
 * Feature groups a choice sets, without those that hold only tunables.
 */
export const RENDER_FEATURE_CHOICE_GROUPS: ReadonlyArray<keyof IRenderFeatureSettings> = Object.keys(SCHEMA) as Array<
  keyof IRenderFeatureSettings
>;

/**
 * Parses a stored choice, dropping values the features do not take and clamping numbers to their bounds.
 *
 * @param stored - Parsed stored value.
 * @returns The choice, or the default when nothing is usable.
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
 * Returns every feature as a choice sets it.
 */
export function resolveRenderFeatures(choice: IRenderFeatureChoice): IRenderFeatureSettings {
  return resolveRenderSettings(SCHEMA, RENDER_PRESETS[choice.preset], choice.overrides) as IRenderFeatureSettings;
}

/**
 * Returns whether a choice differs from its preset, which a settings view shows as custom.
 */
export function isRenderFeatureChoiceCustom(choice: IRenderFeatureChoice): boolean {
  return !isSameRenderSettings(SCHEMA, resolveRenderFeatures(choice), RENDER_PRESETS[choice.preset]);
}

/**
 * Returns whether a feature group differs from the preset's.
 *
 * @param features - Features as the choice resolves them.
 * @param preset - Preset of the choice.
 * @param group - Feature group to compare.
 */
export function isRenderFeatureCustom(
  features: IRenderFeatureSettings,
  preset: ERenderPreset,
  group: keyof IRenderFeatureSettings
): boolean {
  return !isSameRenderFeature(group, features[group], RENDER_PRESETS[preset][group]);
}

/**
 * Returns whether two values of a feature group are the same, setting by setting.
 */
export function isSameRenderFeature<K extends keyof IRenderFeatureSettings>(
  group: K,
  a: IRenderFeatureSettings[K],
  b: IRenderFeatureSettings[K]
): boolean {
  return isSameRenderSettings((SCHEMA as { readonly [key: string]: TRenderSettingNode })[group], a, b);
}

/**
 * Merges changes into the overrides of a preset, setting by setting.
 *
 * @param overrides - Overrides so far.
 * @param changes - Changes, which replace the overrides of the same settings.
 */
export function mergeRenderFeatureOverrides(
  overrides: IRenderFeatureOverrides,
  changes: IRenderFeatureOverrides
): IRenderFeatureOverrides {
  return (mergeRenderSettings(SCHEMA, overrides, changes) ?? {}) as IRenderFeatureOverrides;
}

/**
 * Lists the settings that reading against the schema dropped or changed.
 *
 * @param sent - Settings as given or stored.
 * @param kept - Settings the reading kept.
 * @returns Dotted path of each setting not kept as given.
 */
export function listUnkeptRenderSettings(sent: unknown, kept: unknown): Array<string> {
  return listUnkept(sent, kept, "");
}

/**
 * Returns a node without its tunables, or undefined when nothing else is left.
 */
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
  // An absent value leaves the setting to the preset, so nothing is lost.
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
