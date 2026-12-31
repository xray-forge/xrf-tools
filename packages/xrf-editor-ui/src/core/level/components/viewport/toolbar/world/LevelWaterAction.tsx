import { useInjection } from "@wirestate/react";
import { formatPercent } from "@xrf/format";
import { ERenderWaterMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { assertExhaustive, Optional } from "@xrf/types";
import { EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { EditorPopoverToggle } from "@xrf/ui/editor/popover-toggle";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { WaterIcon } from "@xrf/ui/icons/water";
import { ReactElement, useCallback } from "react";

import { useLevelFeature } from "@/core/level/components/viewport/toolbar/use-level-feature";
import {
  LEVEL_SETTINGS_RESET_LABEL,
  useLevelFeatureReset,
} from "@/core/level/components/viewport/toolbar/use-level-feature-reset";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { useLevelViewToggle } from "@/core/level/components/viewport/toolbar/use-level-view-toggle";
import { LevelManualWeatherSlider } from "@/core/level/components/weather/LevelManualWeatherSlider";
import {
  LEVEL_WEATHER_RESET_LABEL,
  useLevelWeatherReset,
} from "@/core/level/components/weather/use-level-weather-reset";
import { describeLevelFeatureToggle, toLevelModeFeature } from "@/core/level/lib/features/level-feature-options";
import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";
import { LEVEL_MANUAL_WEATHER_WATER_KEYS } from "@/core/level/lib/weather/level-manual-weather-groups";
import { LevelDrawingService } from "@/core/level/services/level-drawing";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { RenderSettingEntries } from "@/core/render/components/settings/RenderSettingEntries";
import { RenderSettingSection } from "@/core/render/components/settings/RenderSettingSection";
import {
  RENDER_ENHANCED_WATER_SETTINGS,
  RENDER_WATER_SETTINGS,
} from "@/core/render/lib/features/world/render-water-choices";
import {
  TRenderReflectionSettings,
  TRenderRefractiveWaterSettings,
  TRenderWaterSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Describes how water that is on is drawn.
 */
function describeDrawnWater({ mode, isSoft, isDistorted }: TRenderWaterSettings): string {
  const distorting: string = isDistorted ? ", distorting" : "";

  switch (mode) {
    case ERenderWaterMode.SKY_REFLECTION:
      return `Water reflecting the sky${isSoft ? ", soft" : ""}${distorting}`;
    case ERenderWaterMode.REFRACTIVE:
      return `Refractive water refracting what lies under it${distorting}`;
    case ERenderWaterMode.FLAT_COLOR:
      return "Still water in the flat colour of its texture";
    default:
      return assertExhaustive(mode);
  }
}

/**
 * Toolbar popover for the water: its mode, waves, depth, reflection, distortion and the weather's reflection strength.
 *
 * Refractive settings are disabled while another water is drawn.
 */
export function LevelWaterAction({
  "data-testid": dataTestId = "level-water-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const weatherService: LevelWeatherService = useInjection(LevelWeatherService);
  const drawingService: LevelDrawingService = useInjection(LevelDrawingService);
  const { settings, features, drawn } = useLevelRenderFeatures();
  const { isOn, toggle } = useLevelViewToggle("isWaterVisible");
  const { state, set, setNested } = useLevelFeature("water");
  const onReset: Optional<() => void> = useLevelFeatureReset("water");
  const onWeatherReset: Optional<() => void> = useLevelWeatherReset(LEVEL_MANUAL_WEATHER_WATER_KEYS);
  // Current keyframe, whose `water_intensity` scales the reflection.
  const manual: ILevelManualWeather = weatherService.shown;
  const water: TRenderWaterSettings = state.value;
  const isRefractive: boolean = water.mode === ERenderWaterMode.REFRACTIVE;
  // Water reflection is set in the Reflections group, which shares its ray tracing with other surfaces.
  const reflections: TRenderReflectionSettings = toLevelModeFeature("reflections", settings, features);
  const isReflectionTraced: boolean = drawingService.isTraceable && reflections.isTraced;

  const onSetRefractive = useCallback(
    (part: Partial<TRenderRefractiveWaterSettings>): void => setNested("refractive", part),
    [setNested]
  );

  return (
    <EditorPopoverToggle
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Water"}
      description={describeLevelFeatureToggle({
        isAvailable: state.isAvailable,
        isOn,
        label: "Water",
        off: "Water off, what lies under it showing",
        on: describeDrawnWater(water),
      })}
      icon={<WaterIcon />}
      isOn={isOn && state.isAvailable}
      isDisabled={!state.isAvailable}
      toggleLabel={"Water"}
      resetLabel={LEVEL_SETTINGS_RESET_LABEL}
      onToggle={toggle}
      onReset={onReset}
    >
      <RenderSettingEntries
        settings={RENDER_WATER_SETTINGS}
        names={["mode", "isSoft"]}
        group={water}
        features={drawn}
        onSet={set}
      />

      <EditorPopoverGroupSection label={"Waves"}>
        <RenderSettingEntries
          settings={RENDER_WATER_SETTINGS}
          names={["waveHeight", "waveSpeed", "ripple"]}
          group={water}
          features={drawn}
          onSet={set}
        />

        <RenderSettingEntries
          settings={RENDER_ENHANCED_WATER_SETTINGS}
          names={["parallaxHeight", "flow", "calmFlow", "variation", "ripples"]}
          group={water.refractive}
          features={drawn}
          onSet={onSetRefractive}
        />
      </EditorPopoverGroupSection>

      <EditorPopoverGroupSection label={"Under the surface"}>
        <RenderSettingEntries
          settings={RENDER_ENHANCED_WATER_SETTINGS}
          names={["refraction", "turbidity", "softBorder", "caustics"]}
          group={water.refractive}
          features={drawn}
          onSet={onSetRefractive}
        />
      </EditorPopoverGroupSection>

      <EditorPopoverGroupSection
        label={"Reflection"}
        note={
          isRefractive
            ? !reflections.isWaterReflected
              ? "It reflects the sky's cube alone: Reflections, Water reflects the screen."
              : isReflectionTraced
                ? "It reflects the screen, what that misses ray-traced: Reflections, Water and Ray tracing."
                : "It reflects the screen, the sky's cube where that misses: Reflections, Water and Ray tracing."
            : undefined
        }
      >
        <RenderSettingEntries
          settings={RENDER_WATER_SETTINGS}
          names={["reflection"]}
          group={water}
          features={drawn}
          onSet={set}
        />

        <RenderSettingEntries
          settings={RENDER_ENHANCED_WATER_SETTINGS}
          names={["reflectivity", "reflectionBlur", "blurNoise", "specular", "vibrance"]}
          group={water.refractive}
          features={drawn}
          onSet={onSetRefractive}
        />
      </EditorPopoverGroupSection>

      <RenderSettingSection
        settings={RENDER_WATER_SETTINGS}
        name={"isDistorted"}
        names={["distortion"]}
        group={water}
        features={drawn}
        onSet={set}
      />

      <EditorPopoverGroupSection label={"Weather"} resetLabel={LEVEL_WEATHER_RESET_LABEL} onReset={onWeatherReset}>
        <LevelManualWeatherSlider
          field={"waterIntensity"}
          label={"Intensity"}
          manual={manual}
          format={formatPercent}
          onEdit={weatherService.editManual}
        />
      </EditorPopoverGroupSection>
    </EditorPopoverToggle>
  );
}
