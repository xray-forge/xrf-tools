import { LevelWeatherCycle } from "@xrf/ipc/types/xrf-level-source";
import { WorldWeatherEffectReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverNote } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { LevelWeatherCycleSelect } from "@/core/level/components/weather/LevelWeatherCycleSelect";
import { LevelWeatherEffectSelect } from "@/core/level/components/weather/LevelWeatherEffectSelect";
import { LevelWeatherSeedNote } from "@/core/level/components/weather/LevelWeatherSeedNote";
import { LevelWeatherSourceChoice } from "@/core/level/components/weather/LevelWeatherSourceChoice";
import { ILevelWeatherCycleChoice } from "@/core/level/lib/weather/level-weather-cycle-choice";
import { ILevelWeatherSeed } from "@/core/level/lib/weather/level-weather-seed";
import { ELevelWeatherSource } from "@/core/level/lib/weather/level-weather-source";

interface ILevelWeatherPlaySectionProps extends BaseComponentProps {
  source: ELevelWeatherSource;
  /** Whether a cycle is ready to play. */
  isPlayable: boolean;
  /** Whether the manual keyframe lights the level. */
  isManual: boolean;
  /** Source of the manual keyframe's first values, or null when no played weather gave them. */
  seed: Nullable<ILevelWeatherSeed>;
  /** Reason the last requested cycle does not play, or null. */
  failure: Nullable<string>;
  /** The level's `weathers` value when it names no cycle of the game, so the game's scripts choose; otherwise null. */
  unfollowed: Nullable<string>;
  cycles: ReadonlyArray<ILevelWeatherCycleChoice>;
  /** Selected cycle, or null for none. */
  cycle: Nullable<string>;
  /** Cycle being read, or null. */
  reading: Nullable<string>;
  effects: ReadonlyArray<LevelWeatherCycle>;
  /** Playing effect, or null for none. */
  effect: Nullable<WorldWeatherEffectReport>;
  onSource: (source: ELevelWeatherSource) => void;
  onCycle: (name: string) => void;
  onEffect: (name: Nullable<string>) => void;
}

/**
 * Source that lights the level, with the weather cycle and the effect over it.
 */
export function LevelWeatherPlaySection({
  "data-testid": dataTestId = "level-weather-play-section",
  id,
  className,
  source,
  isPlayable,
  isManual,
  seed,
  failure,
  unfollowed,
  cycles,
  cycle,
  reading,
  effects,
  effect,
  onSource,
  onCycle,
  onEffect,
}: ILevelWeatherPlaySectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Lit by"}>
      <div className={"flex flex-col gap-1"}>
        <LevelWeatherSourceChoice source={source} isPlayable={isPlayable} onChange={onSource} />

        {failure ? <EditorPopoverNote tone={"warning"}>{failure}</EditorPopoverNote> : null}

        {unfollowed ? (
          <EditorPopoverNote>
            {`The level's weathers = ${unfollowed} names no cycle here, so the game's scripts choose. The game's own cycle plays.`}
          </EditorPopoverNote>
        ) : null}

        {isManual ? <LevelWeatherSeedNote seed={seed} /> : null}

        <LevelWeatherCycleSelect cycles={cycles} selected={cycle} reading={reading} onSelect={onCycle} />

        <LevelWeatherEffectSelect effects={effects} playing={effect} onPlay={onEffect} />
      </div>
    </EditorPanelSection>
  );
}
