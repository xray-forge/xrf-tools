import { AssetRule, AssetTally, EAssetRule } from "@xrf/ipc/types/xrf-asset-pipeline";

/** Every rule, in the order `xrf-cli gamedata compile --kinds` lists them: a rule's units before those built from them. */
export const ASSET_RULES: ReadonlyArray<AssetRule> = [
  EAssetRule.KEPT,
  EAssetRule.MODEL,
  EAssetRule.PARTICLES,
  EAssetRule.SPAWN,
  EAssetRule.LEVEL,
  EAssetRule.GAME_SPAWN,
];

/** What each rule's units are, as a row names them. */
export const ASSET_RULE_LABELS: Readonly<Record<AssetRule, string>> = {
  [EAssetRule.KEPT]: "Kept files",
  [EAssetRule.MODEL]: "Models",
  [EAssetRule.PARTICLES]: "Particle library",
  [EAssetRule.SPAWN]: "Spawns",
  [EAssetRule.LEVEL]: "Levels",
  [EAssetRule.GAME_SPAWN]: "Game spawns",
};

/**
 * @param rules - How many files each rule gave.
 * @returns The files every rule gave together.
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
