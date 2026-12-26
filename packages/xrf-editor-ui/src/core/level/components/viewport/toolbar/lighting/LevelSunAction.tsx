import { useInjection } from "@wirestate/react";
import { EMPTY_ARRAY } from "@xrf/collections";
import { formatCount, formatDegrees } from "@xrf/format";
import { LevelSunDescription } from "@xrf/ipc/types/xrf-level-source";
import { ERenderVolumetricMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable, Optional } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorPopoverAction } from "@xrf/ui/editor/popover-action";
import { EditorPopoverContent } from "@xrf/ui/editor/popover-content";
import { EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { EditorPopoverNote, EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { LightModeIcon } from "@xrf/ui/icons/light-mode";
import { WbSunnyIcon } from "@xrf/ui/icons/wb-sunny";
import { ReactElement, useCallback, useMemo } from "react";

import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { LevelManualWeatherSlider } from "@/core/level/components/weather/LevelManualWeatherSlider";
import { LevelManualWeatherVectorField } from "@/core/level/components/weather/LevelManualWeatherVectorField";
import { LevelWeatherSunSelect } from "@/core/level/components/weather/LevelWeatherSunSelect";
import {
  LEVEL_WEATHER_RESET_LABEL,
  useLevelWeatherReset,
} from "@/core/level/components/weather/use-level-weather-reset";
import { toLevelModeFeature } from "@/core/level/lib/features/level-feature-options";
import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { ILevelManualWeather, toLevelManualSun } from "@/core/level/lib/weather/level-manual-weather";
import { LEVEL_MANUAL_WEATHER_SUN_KEYS } from "@/core/level/lib/weather/level-manual-weather-groups";
import {
  ILevelSunShaftsOptions,
  LEVEL_SUN_SHAFTS_MINIMUM_LIMITS,
  LEVEL_SUN_SHAFTS_STEPS_LIMITS,
} from "@/core/level/lib/weather/level-sun-shafts-options";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { LevelWeatherPlaybackService } from "@/core/level/services/level-weather-playback";

/**
 * Toolbar popover for the sun, ambient and hemisphere light of the weather, the lens flare and the sun shafts.
 */
export function LevelSunAction({
  "data-testid": dataTestId = "level-sun-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewService: LevelViewService = useInjection(LevelViewService);
  const weatherService: LevelWeatherService = useInjection(LevelWeatherService);
  const loadService: LevelLoadService = useInjection(LevelLoadService);
  const weatherPlaybackService: LevelWeatherPlaybackService = useInjection(LevelWeatherPlaybackService);
  const manual: ILevelManualWeather = weatherService.shown;
  const { settings, features } = useLevelRenderFeatures();
  // Froxel volumetrics replace the engine's sun shaft march, so its step count has no effect.
  const isMarched: boolean =
    toLevelModeFeature("volumetric", settings, features).mode !== ERenderVolumetricMode.FROXELS;
  // Sun the open level was compiled with, or null when the level names none.
  const sun: Nullable<LevelSunDescription> = loadService.level.value?.selected.value.sun ?? null;
  // `suns.ltx` section of the sun or moon in the sky, or null when neither shows.
  const drawnSun: Nullable<string> = weatherPlaybackService.drawnSun;
  // Lens flares a keyframe can name in `sun`.
  const suns: ReadonlyArray<string> = weatherService.description.value?.suns ?? EMPTY_ARRAY;
  const options: ILevelViewOptions = viewService.options;
  const sunShafts: ILevelSunShaftsOptions = weatherService.sunShafts;
  const compiled = useMemo(() => toLevelManualSun(sun?.direction ?? null), [sun]);

  // `setHP` turns the light by the altitude as its heading and tilts it down by the longitude.
  const reading: string = `${formatDegrees(-manual.sunLongitude)} up at a bearing of ${formatDegrees(manual.sunAltitude)}`;
  const onWeatherReset: Optional<() => void> = useLevelWeatherReset(LEVEL_MANUAL_WEATHER_SUN_KEYS);

  // The level's baked occlusion was computed for the compiled sun.
  const onUseCompiled = useCallback(() => {
    if (compiled) {
      weatherService.editManual(compiled);
    }
  }, [compiled, weatherService]);

  return (
    <EditorPopoverAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Sun"}
      description={drawnSun ? `Sun ${reading}, ${drawnSun} in the sky` : `Sun ${reading}, none in the sky`}
      icon={<WbSunnyIcon />}
      isActive={drawnSun !== null}
    >
      <EditorPopoverContent label={"Sun"}>
        <EditorPopoverGroupSection
          label={"Light"}
          resetLabel={LEVEL_WEATHER_RESET_LABEL}
          actions={
            <EditorIconAction
              label={"Use the level's compiled sun"}
              description={
                compiled
                  ? "Stands the sun where xrLC compiled the level's light, as its baked occlusion assumes"
                  : "This level names no sun"
              }
              icon={<LightModeIcon />}
              isDisabled={!compiled}
              onClick={onUseCompiled}
            />
          }
          onReset={onWeatherReset}
        >
          <LevelManualWeatherVectorField
            field={"sunColor"}
            isColor
            manual={manual}
            onEdit={weatherService.editManual}
          />

          <LevelManualWeatherSlider
            field={"sunAltitude"}
            manual={manual}
            format={formatDegrees}
            onEdit={weatherService.editManual}
          />

          <LevelManualWeatherSlider
            field={"sunLongitude"}
            manual={manual}
            format={formatDegrees}
            onEdit={weatherService.editManual}
          />

          <LevelManualWeatherVectorField
            field={"ambientColor"}
            isColor
            manual={manual}
            onEdit={weatherService.editManual}
          />

          <LevelManualWeatherVectorField
            field={"hemisphereColor"}
            isColor
            manual={manual}
            onEdit={weatherService.editManual}
          />
        </EditorPopoverGroupSection>

        <EditorPopoverGroupSection
          label={"Lens flares"}
          description={"Draws the flares over the frame; the sun's sprite and glow draw either way."}
          isOn={options.isLensFlared}
          onToggle={() => viewService.toggleOption("isLensFlared")}
        >
          <LevelWeatherSunSelect
            value={manual.sun}
            suns={suns}
            onChange={(sun: string) => weatherService.editManual({ sun })}
          />
        </EditorPopoverGroupSection>

        <EditorPopoverGroupSection
          label={"Sun shafts"}
          description={"Draws the sun's light through the air, cut by its shadow."}
          isOn={options.isSunShafted}
          onToggle={() => viewService.toggleOption("isSunShafted")}
        >
          <LevelManualWeatherSlider
            field={"sunShaftsIntensity"}
            label={"Intensity"}
            manual={manual}
            format={(value: number) => value.toFixed(2)}
            onEdit={weatherService.editManual}
          />

          <EditorPopoverSliderRow
            label={"Steps"}
            hint={"Game setting: r2_sunshafts_quality steps 20, 20 and 40 (vanilla), 15, 25 and 30 (extended)"}
            value={sunShafts.steps}
            isDisabled={!isMarched}
            {...LEVEL_SUN_SHAFTS_STEPS_LIMITS}
            format={formatCount}
            onChange={(steps: number) => weatherService.setSunShafts({ ...sunShafts, steps })}
          />

          {isMarched ? null : (
            <EditorPopoverNote>
              The froxel volumetrics draw the shafts; their steps apply with light shafts.
            </EditorPopoverNote>
          )}

          <EditorPopoverSliderRow
            label={"Minimum"}
            hint={"Game setting: r2_sunshafts_min"}
            value={sunShafts.minimum}
            {...LEVEL_SUN_SHAFTS_MINIMUM_LIMITS}
            format={(value: number) => value.toFixed(2)}
            onChange={(minimum: number) => weatherService.setSunShafts({ ...sunShafts, minimum })}
          />
        </EditorPopoverGroupSection>
      </EditorPopoverContent>
    </EditorPopoverAction>
  );
}
