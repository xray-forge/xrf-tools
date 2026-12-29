import { useInjection } from "@wirestate/react";
import { formatPercent } from "@xrf/format";
import {
  ERenderAmbientOcclusionMethod,
  ERenderIndirectLightMode,
  RenderAmbientOcclusionMethod,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { Optional } from "@xrf/types";
import { EditorPopoverGroup, EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { EditorPopoverChoiceRow, EditorPopoverNote, EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { GradientIcon } from "@xrf/ui/icons/gradient";
import { ReactElement, useCallback } from "react";

import { LevelModeSettingsSection } from "@/core/level/components/viewport/toolbar/LevelModeSettingsSection";
import { useLevelFeature } from "@/core/level/components/viewport/toolbar/use-level-feature";
import {
  LEVEL_GAME_RESET_LABEL,
  LEVEL_SETTINGS_RESET_LABEL,
  useLevelFeatureReset,
} from "@/core/level/components/viewport/toolbar/use-level-feature-reset";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { toLevelModeFeature } from "@/core/level/lib/features/level-feature-options";
import { DEFAULT_LEVEL_HEMI_STRENGTH, ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { LevelDrawingService } from "@/core/level/services/level-drawing";
import { LevelViewService } from "@/core/level/services/level-view";
import { RenderSettingEntries } from "@/core/render/components/settings/RenderSettingEntries";
import { RenderSettingEntry } from "@/core/render/components/settings/RenderSettingEntry";
import { describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import {
  describeRenderAmbientOcclusionMethod,
  describeRenderAmbientOcclusionSearch,
  formatOcclusionRadius,
  RENDER_AMBIENT_OCCLUSION_GTAO_SETTINGS,
  RENDER_AMBIENT_OCCLUSION_METHOD_OPTIONS,
  RENDER_AMBIENT_OCCLUSION_METHOD_UNTRACED_OPTIONS,
  RENDER_AMBIENT_OCCLUSION_RTAO_SETTINGS,
  RENDER_AMBIENT_OCCLUSION_SETTINGS,
  RENDER_AMBIENT_OCCLUSION_VBAO_SETTINGS,
} from "@/core/render/lib/features/tracing/render-ambient-occlusion-choices";
import {
  TRenderAmbientOcclusionGtaoSettings,
  TRenderAmbientOcclusionRtaoSettings,
  TRenderAmbientOcclusionSettings,
  TRenderAmbientOcclusionVbaoSettings,
  TRenderIndirectLightSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Toolbar popover for ambient occlusion, screen-space indirect light and the hemisphere occlusion baked by xrLC.
 *
 * The occlusion is GTAO (XeGTAO), VBAO, whose visibility bitmask lets light pass behind thin objects, or RTAO, which
 * traces the level's geometry. RTAO needs a GPU with ray tracing and falls back to VBAO.
 */
export function LevelOcclusionAction({
  "data-testid": dataTestId = "level-occlusion-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewService: LevelViewService = useInjection(LevelViewService);
  const drawingService: LevelDrawingService = useInjection(LevelDrawingService);
  const { settings, features, drawn } = useLevelRenderFeatures();
  const { state, set, setNested } = useLevelFeature("ambientOcclusion");
  const onOcclusionReset: Optional<() => void> = useLevelFeatureReset("ambientOcclusion");

  const options: ILevelViewOptions = viewService.options;
  const hemiStrength: number = viewService.hemiStrength;
  // Indirect light, which the occlusion's search gathers.
  const indirectLight: TRenderIndirectLightSettings = toLevelModeFeature("indirectLight", settings, features);
  const isTraceable: boolean = drawingService.isTraceable;
  const occlusion: TRenderAmbientOcclusionSettings = state.value;
  const vbao: TRenderAmbientOcclusionVbaoSettings = occlusion.vbao;
  const isScreen: boolean = options.isOccluded && state.isAvailable;
  const isGtao: boolean = occlusion.method === ERenderAmbientOcclusionMethod.GTAO;
  const isRtao: boolean = occlusion.method === ERenderAmbientOcclusionMethod.RTAO;
  // VBAO and RTAO both accumulate over frames and bounce light from creases.
  const isGathered: boolean = occlusion.method !== ERenderAmbientOcclusionMethod.GTAO;
  const isUntraced: boolean = isRtao && !isTraceable;
  // VBAO is chosen, or replaces RTAO on a GPU without ray tracing.
  const isVbaoSearched: boolean = occlusion.method === ERenderAmbientOcclusionMethod.VBAO || isUntraced;
  const isIndirect: boolean = indirectLight.mode === ERenderIndirectLightMode.SCREEN_SPACE;

  const onSetVbao = useCallback(
    (part: Partial<TRenderAmbientOcclusionVbaoSettings>): void => setNested("vbao", part),
    [setNested]
  );
  const onSetGtao = useCallback(
    (part: Partial<TRenderAmbientOcclusionGtaoSettings>): void => setNested("gtao", part),
    [setNested]
  );
  const onSetRtao = useCallback(
    (part: Partial<TRenderAmbientOcclusionRtaoSettings>): void => setNested("rtao", part),
    [setNested]
  );
  const onBakedReset = useCallback(() => viewService.setHemiStrength(DEFAULT_LEVEL_HEMI_STRENGTH), [viewService]);

  return (
    <EditorPopoverGroup
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Ambient light"}
      description={[
        isScreen
          ? `${describeRenderAmbientOcclusionMethod(occlusion.method)} occlusion over ` +
            `${formatOcclusionRadius(occlusion.radius)}, ` +
            describeRenderAmbientOcclusionSearch(occlusion)
          : "Ambient occlusion off",
        isIndirect ? "indirect light" : null,
        options.isBaked ? `baked at ${formatPercent(hemiStrength)}` : "baked off",
      ]
        .filter((it): it is string => it !== null)
        .join(", ")}
      icon={<GradientIcon />}
      isActive={isScreen || isIndirect || options.isBaked}
    >
      <EditorPopoverGroupSection
        label={"Ambient occlusion"}
        description={state.isAvailable ? undefined : "Off in Settings, under Rendering"}
        isOn={isScreen}
        isDisabled={!state.isAvailable}
        resetLabel={LEVEL_SETTINGS_RESET_LABEL}
        onToggle={() => viewService.toggleOption("isOccluded")}
        onReset={onOcclusionReset}
      >
        <EditorPopoverChoiceRow
          label={RENDER_AMBIENT_OCCLUSION_SETTINGS.method.label}
          options={
            isTraceable ? RENDER_AMBIENT_OCCLUSION_METHOD_OPTIONS : RENDER_AMBIENT_OCCLUSION_METHOD_UNTRACED_OPTIONS
          }
          value={occlusion.method}
          onChange={(method: RenderAmbientOcclusionMethod) => set({ method })}
        />

        <EditorPopoverNote>
          {isUntraced
            ? "RTAO needs a GPU that traces rays: VBAO searches in its place."
            : describeRenderSettingChoice(RENDER_AMBIENT_OCCLUSION_SETTINGS.method, occlusion.method, occlusion, drawn)}
        </EditorPopoverNote>

        {isGtao ? (
          <RenderSettingEntries
            settings={RENDER_AMBIENT_OCCLUSION_GTAO_SETTINGS}
            names={["slices", "steps"]}
            group={occlusion.gtao}
            features={drawn}
            onSet={onSetGtao}
          />
        ) : (
          // VBAO's search settings, disabled while RTAO traces instead.
          <RenderSettingEntries
            settings={RENDER_AMBIENT_OCCLUSION_VBAO_SETTINGS}
            names={["slices", "steps"]}
            group={vbao}
            features={drawn}
            isDisabled={!isVbaoSearched}
            onSet={onSetVbao}
          />
        )}

        <RenderSettingEntry
          settings={RENDER_AMBIENT_OCCLUSION_RTAO_SETTINGS}
          name={"rays"}
          group={occlusion.rtao}
          features={drawn}
          isDisabled={!isRtao || isUntraced}
          onSet={onSetRtao}
        />

        <RenderSettingEntries
          settings={RENDER_AMBIENT_OCCLUSION_SETTINGS}
          names={["radius", "strength", "plantStrength"]}
          group={occlusion}
          features={drawn}
          onSet={set}
        />

        <RenderSettingEntry
          settings={RENDER_AMBIENT_OCCLUSION_VBAO_SETTINGS}
          name={"thickness"}
          group={vbao}
          features={drawn}
          isDisabled={!isVbaoSearched}
          onSet={onSetVbao}
        />

        <RenderSettingEntries
          settings={RENDER_AMBIENT_OCCLUSION_VBAO_SETTINGS}
          names={["bounce", "accumulation"]}
          group={vbao}
          features={drawn}
          isDisabled={!isGathered}
          onSet={onSetVbao}
        />
      </EditorPopoverGroupSection>

      <LevelModeSettingsSection feature={"indirectLight"} />

      <EditorPopoverGroupSection
        label={"Baked light"}
        description={"The hemisphere occlusion xrLC baked into the level, which shades the sky's light."}
        isOn={options.isBaked}
        resetLabel={LEVEL_GAME_RESET_LABEL}
        onToggle={() => viewService.toggleOption("isBaked")}
        onReset={hemiStrength === DEFAULT_LEVEL_HEMI_STRENGTH ? undefined : onBakedReset}
      >
        <EditorPopoverSliderRow
          label={"Strength"}
          value={hemiStrength}
          min={0}
          max={1}
          step={0.05}
          isDisabled={!options.isBaked}
          format={formatPercent}
          onChange={viewService.setHemiStrength}
        />
      </EditorPopoverGroupSection>
    </EditorPopoverGroup>
  );
}
