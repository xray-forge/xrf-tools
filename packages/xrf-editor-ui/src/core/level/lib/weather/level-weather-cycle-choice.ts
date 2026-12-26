import { formatCount } from "@xrf/format";
import { EWeatherCycleKind, LevelWeatherOption } from "@xrf/ipc/types/xrf-environment";
import { EnvironmentCycleEntry, LevelWeatherDescription } from "@xrf/ipc/types/xrf-level-source";
import { Nullable } from "@xrf/types";

/**
 * Weather cycle offered to play.
 */
export interface ILevelWeatherCycleChoice {
  name: string;
  /** Whether the level's `weathers` key resolves to the cycle. */
  isOffered: boolean;
  /** Graph states or Atmosfear presets that play the cycle, as `graph: state`. */
  states: Array<string>;
  keyframes: number;
  findings: number;
}

/**
 * Returns the cycles the level resolves to, in its own order, then the game's other cycles by name.
 */
export function listLevelWeatherCycles(description: LevelWeatherDescription): Array<ILevelWeatherCycleChoice> {
  const offered: Array<ILevelWeatherCycleChoice> = description.offered.map((cycle) => ({
    findings: cycle.findings.length,
    isOffered: true,
    keyframes: cycle.keyframes.length,
    name: cycle.name,
    states: description.weather.options
      .filter((option: LevelWeatherOption) => option.cycle === cycle.name && option.graph !== null)
      .map((option: LevelWeatherOption) => (option.state ? `${option.graph}: ${option.state}` : String(option.graph))),
  }));
  const names: Set<string> = new Set(offered.map((it) => it.name));
  const others: Array<ILevelWeatherCycleChoice> = description.cycles
    .filter((entry: EnvironmentCycleEntry) => entry.kind === EWeatherCycleKind.CYCLE && !names.has(entry.name))
    .sort((a: EnvironmentCycleEntry, b: EnvironmentCycleEntry) => a.name.localeCompare(b.name))
    .map((entry: EnvironmentCycleEntry) => ({
      findings: entry.findings,
      isOffered: false,
      keyframes: entry.keyframes,
      name: entry.name,
      states: [],
    }));

  return [...offered, ...others];
}

/**
 * Formats the number of keyframes of a cycle or effect.
 */
export function formatLevelWeatherKeyframes(keyframes: number): string {
  return `${formatCount(keyframes)} ${keyframes === 1 ? "keyframe" : "keyframes"}`;
}

/**
 * Formats the number of problems found in a cycle or effect, or returns null for none.
 */
export function formatLevelWeatherFindings(findings: number): Nullable<string> {
  return findings ? `${formatCount(findings)} ${findings === 1 ? "finding" : "findings"}` : null;
}
