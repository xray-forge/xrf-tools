import { AssetRule, AssetTally, EAssetRule } from "@xrf/ipc/types/xray-asset-pipeline";

/**
 * Asset rules in the order `xrf-cli xray-gamedata compile --kinds` lists them, each before the rules that build on it.
 */
export const ASSET_RULES: ReadonlyArray<AssetRule> = [
  EAssetRule.KEPT,
  EAssetRule.MODEL,
  EAssetRule.PARTICLES,
  EAssetRule.SPAWN,
  EAssetRule.LEVEL,
  EAssetRule.GAME_SPAWN,
];

/**
 * Display name of each rule's units.
 */
export const ASSET_RULE_LABELS: Readonly<Record<AssetRule, string>> = {
  [EAssetRule.KEPT]: "Kept files",
  [EAssetRule.MODEL]: "Models",
  [EAssetRule.PARTICLES]: "Particle library",
  [EAssetRule.SPAWN]: "Spawns",
  [EAssetRule.LEVEL]: "Levels",
  [EAssetRule.GAME_SPAWN]: "Game spawns",
};

/**
 * Sums the file counts of all rules.
 */
export function sumAssetTallies(rules: Partial<Record<AssetRule, AssetTally>>): AssetTally {
  return Object.values(rules).reduce<AssetTally>(
    (total: AssetTally, tally: AssetTally) => ({
      written: total.written + tally.written,
      unchanged: total.unchanged + tally.unchanged,
      current: total.current + tally.current,
    }),
    { written: 0, unchanged: 0, current: 0 }
  );
}
