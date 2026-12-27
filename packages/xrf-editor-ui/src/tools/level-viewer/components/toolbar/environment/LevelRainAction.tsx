import { useInjection } from "@wirestate/react";
import { EMPTY_ARRAY } from "@xrf/collections";
import { formatPercent, formatSeconds } from "@xrf/format";
import { ThunderboltCollection } from "@xrf/ipc/types/xrf-environment";
import { ERenderRainDropsMode, ERenderRainMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { Optional } from "@xrf/types";
import { EditorPopoverGroup, EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { WaterDropIcon } from "@xrf/ui/icons/water-drop";
import { ReactElement } from "react";

import { useLevelFeatureOverride } from "@/core/level/components/viewport/toolbar/use-level-feature-override";
import {
  LEVEL_SETTINGS_RESET_LABEL,
  useLevelFeatureReset,
} from "@/core/level/components/viewport/toolbar/use-level-feature-reset";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { LevelManualWeatherSlider } from "@/core/level/components/weather/LevelManualWeatherSlider";
import { LevelManualWeatherVectorField } from "@/core/level/components/weather/LevelManualWeatherVectorField";
import {
  LEVEL_WEATHER_RESET_LABEL,
  useLevelWeatherReset,
} from "@/core/level/components/weather/use-level-weather-reset";
import { toLevelModeFeature, withoutLevelFeatureKeys } from "@/core/level/lib/features/level-feature-options";
import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";
import {
  LEVEL_MANUAL_WEATHER_RAIN_KEYS,
  LEVEL_MANUAL_WEATHER_THUNDER_KEYS,
} from "@/core/level/lib/weather/level-manual-weather-groups";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { RenderSettingEntries } from "@/core/render/components/settings/RenderSettingEntries";
import { describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import { formatRainShare, RENDER_RAIN_SETTINGS } from "@/core/render/lib/features/world/render-rain-choices";
import { TRenderRainSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { LevelWeatherCollectionSelect } from "@/tools/level-viewer/components/weather/LevelWeatherCollectionSelect";

/**
 * Rain settings that the drops section edits and resets.
 */
const RAIN_DROPS_KEYS: ReadonlyArray<keyof TRenderRainSettings> = [
  "drops",
  "dropSquare",
  "ringDistance",
  "ringStrength",
  "ringSize",
];

/**
 * Rain settings that the puddles section edits and resets: all the others.
 */
const RAIN_PUDDLES_KEYS: ReadonlyArray<keyof TRenderRainSettings> = (
  Object.keys(RENDER_RAIN_SETTINGS) as Array<keyof TRenderRainSettings>
).filter((key: keyof TRenderRainSettings) => !RAIN_DROPS_KEYS.includes(key));

/**
 * Toolbar popover for the rain, its drops and rings, thunderbolts and puddles.
 *
 * Each section resets only its own values.
 */
export function LevelRainAction({
  "data-testid": dataTestId = "level-rain-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewService: LevelViewService = useInjection(LevelViewService);
  const weatherService: LevelWeatherService = useInjection(LevelWeatherService);
  const { settings, features, drawn } = useLevelRenderFeatures();
  const { set } = useLevelFeatureOverride("rain");
  const onRainReset: Optional<() => void> = useLevelWeatherReset(LEVEL_MANUAL_WEATHER_RAIN_KEYS);
  const onThunderReset: Optional<() => void> = useLevelWeatherReset(LEVEL_MANUAL_WEATHER_THUNDER_KEYS);
  const onDropsReset: Optional<() => void> = useLevelFeatureReset(
    "rain",
    withoutLevelFeatureKeys(features.rain, RAIN_DROPS_KEYS)
  );
  const onPuddlesReset: Optional<() => void> = useLevelFeatureReset(
    "rain",
    withoutLevelFeatureKeys(features.rain, RAIN_PUDDLES_KEYS)
  );

  const { isRainy, isThundering } = viewService.options;

  // The manual keyframe, or the weather's current mix, which the first edit copies into it.
  const manual: ILevelManualWeather = weatherService.shown;
  const collections: ReadonlyArray<ThunderboltCollection> =
    weatherService.description.value?.thunderboltCollections ?? EMPTY_ARRAY;
  const rain: TRenderRainSettings = toLevelModeFeature("rain", settings, features);
  const isRaining: boolean = isRainy && manual.rainDensity > 0;
  const isStriking: boolean = isThundering && manual.thunderboltCollection !== "";
  const isPuddled: boolean = rain.mode === ERenderRainMode.PUDDLES;
  const isRefracted: boolean = rain.drops === ERenderRainDropsMode.REFRACTIVE_DROPS;

  return (
    <EditorPopoverGroup
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Rain"}
      description={[
        isRaining ? `Rain at ${formatPercent(manual.rainDensity)}` : isRainy ? "No rain" : "Rain off",
        isStriking ? `bolts of ${manual.thunderboltCollection}` : isThundering ? "no thunder" : "thunder off",
        isPuddled ? `puddles at ${formatRainShare(rain.puddles)} of the sites` : "no puddles",
      ].join(", ")}
      icon={<WaterDropIcon />}
      isActive={isRaining || isStriking || isPuddled}
    >
      <EditorPopoverGroupSection
        label={"Rain"}
        isOn={isRainy}
        resetLabel={LEVEL_WEATHER_RESET_LABEL}
        onToggle={() => viewService.toggleOption("isRainy")}
        onReset={onRainReset}
      >
        <LevelManualWeatherSlider
          field={"rainDensity"}
          manual={manual}
          format={formatPercent}
          onEdit={weatherService.editManual}
        />

        <LevelManualWeatherVectorField field={"rainColor"} isColor manual={manual} onEdit={weatherService.editManual} />
      </EditorPopoverGroupSection>

      <EditorPopoverGroupSection
        label={RENDER_RAIN_SETTINGS.drops.label}
        note={describeRenderSettingChoice(RENDER_RAIN_SETTINGS.drops, rain.drops, rain, drawn)}
        isOn={isRefracted}
        resetLabel={LEVEL_SETTINGS_RESET_LABEL}
        onToggle={() =>
          set({ drops: isRefracted ? ERenderRainDropsMode.STREAKS : ERenderRainDropsMode.REFRACTIVE_DROPS })
        }
        onReset={onDropsReset}
      >
        <RenderSettingEntries
          settings={RENDER_RAIN_SETTINGS}
          names={["dropSquare", "ringDistance", "ringStrength", "ringSize"]}
          group={rain}
          features={drawn}
          onSet={set}
        />
      </EditorPopoverGroupSection>

      <EditorPopoverGroupSection
        label={"Thunder"}
        isOn={isThundering}
        resetLabel={LEVEL_WEATHER_RESET_LABEL}
        onToggle={() => viewService.toggleOption("isThundering")}
        onReset={onThunderReset}
      >
        <LevelWeatherCollectionSelect
          value={manual.thunderboltCollection}
          collections={collections}
          onChange={(thunderboltCollection: string) => weatherService.editManual({ thunderboltCollection })}
        />

        <LevelManualWeatherSlider
          field={"thunderboltPeriod"}
          manual={manual}
          format={formatSeconds}
          onEdit={weatherService.editManual}
        />

        <LevelManualWeatherSlider
          field={"thunderboltDuration"}
          manual={manual}
          format={formatSeconds}
          onEdit={weatherService.editManual}
        />
      </EditorPopoverGroupSection>

      <EditorPopoverGroupSection
        label={RENDER_RAIN_SETTINGS.mode.label}
        note={describeRenderSettingChoice(RENDER_RAIN_SETTINGS.mode, rain.mode, rain, drawn)}
        isOn={isPuddled}
        resetLabel={LEVEL_SETTINGS_RESET_LABEL}
        onToggle={() => set({ mode: isPuddled ? ERenderRainMode.WET_SURFACES : ERenderRainMode.PUDDLES })}
        onReset={onPuddlesReset}
      >
        <RenderSettingEntries
          settings={RENDER_RAIN_SETTINGS}
          names={["puddles", "reflectivity", "distance", "ripples", "isReliefFlooded", "pace"]}
          group={rain}
          features={drawn}
          onSet={set}
        />
      </EditorPopoverGroupSection>
    </EditorPopoverGroup>
  );
}
