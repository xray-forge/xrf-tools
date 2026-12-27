import { useInjection } from "@wirestate/react";
import {
  ERenderAntialiasing,
  RenderAntialiasing,
  RenderDlssAvailability,
  RenderDlssPreset,
  RenderRayReconstructionPreset,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable, Optional } from "@xrf/types";
import { EditorPopoverAction } from "@xrf/ui/editor/popover-action";
import { EditorPopoverContent } from "@xrf/ui/editor/popover-content";
import { EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import {
  EditorPopoverChoiceRow,
  EditorPopoverNote,
  EditorPopoverSliderRow,
  EditorPopoverSwitchRow,
} from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { HighQualityIcon } from "@xrf/ui/icons/high-quality";
import { ReactElement, useCallback } from "react";

import { useLevelFeatureOverride } from "@/core/level/components/viewport/toolbar/use-level-feature-override";
import {
  LEVEL_SETTINGS_RESET_LABEL,
  useLevelFeatureReset,
} from "@/core/level/components/viewport/toolbar/use-level-feature-reset";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { useLevelViewToggle } from "@/core/level/components/viewport/toolbar/use-level-view-toggle";
import { describeLevelFeatureToggle, LEVEL_ANTIALIASING_MODES } from "@/core/level/lib/features/level-feature-options";
import { LevelDrawingService } from "@/core/level/services/level-drawing";
import { LevelViewService } from "@/core/level/services/level-view";
import { RenderSettingEntry } from "@/core/render/components/settings/RenderSettingEntry";
import {
  describeRenderAntialiasing,
  isTemporalAntialiasing,
  toDrawnAntialiasing,
} from "@/core/render/lib/features/image/render-antialiasing-choices";
import {
  formatOutputScale,
  RENDER_OUTPUT_SCALE_LIMITS,
  RENDER_RESOLUTION_OPTIONS,
} from "@/core/render/lib/features/image/render-display-choices";
import {
  describeDlssUnavailability,
  describeRayReconstructionUnavailability,
  isRenderSceneLinear,
  RENDER_DLSS_PRESET_SHORT_OPTIONS,
  RENDER_RAY_RECONSTRUCTION_PRESET_OPTIONS,
  RENDER_UPSCALING_SETTINGS,
} from "@/core/render/lib/features/image/render-upscaling-choices";
import { describeRenderSetting, describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import { ERenderResolution } from "@/core/render/lib/settings/device/render-resolution";
import { RenderSettingsService } from "@/core/render/services/render-settings";

const MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderAntialiasing>> = LEVEL_ANTIALIASING_MODES.map(
  (value: RenderAntialiasing) => ({ label: describeRenderAntialiasing(value), value })
);

/**
 * Antialiasing modes for a GPU without DLSS, with DLSS disabled.
 */
const MODE_OPTIONS_WITHOUT_DLSS: ReadonlyArray<IChoiceFormRowOption<RenderAntialiasing>> = MODE_OPTIONS.map(
  (option: IChoiceFormRowOption<RenderAntialiasing>) =>
    option.value === ERenderAntialiasing.DLSS ? { ...option, isDisabled: true } : option
);

/**
 * Toolbar popover for antialiasing, upscaling with ray reconstruction and sharpening, and the output resolution.
 */
export function LevelImageQualityAction({
  "data-testid": dataTestId = "level-image-quality-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewService: LevelViewService = useInjection(LevelViewService);
  const drawingService: LevelDrawingService = useInjection(LevelDrawingService);
  const { settings, features, drawn, output } = useLevelRenderFeatures();
  const { isOn, toggle } = useLevelViewToggle("isAntialiased");
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);
  const { set: setUpscaling } = useLevelFeatureOverride("upscaling");
  const onUpscalingReset: Optional<() => void> = useLevelFeatureReset("upscaling");
  const { set: setOutput } = useLevelFeatureOverride("output");
  const { dlssPreset, rayReconstructionPreset: rayPreset } = drawn.upscaling;
  // Ray reconstruction needs linear light in the scene.
  const isSceneLinear: boolean = isRenderSceneLinear(drawn);
  // Sharpening applies to an upscaled frame, or to one resolved temporally.
  const isUpscaled: boolean = drawingService.isUpscaled;
  // Without DLSS, FSR replaces it; without ray reconstruction, DLSS only upscales.
  const dlss: RenderDlssAvailability = drawingService.dlss;
  const rayReconstruction: RenderDlssAvailability = drawingService.rayReconstruction;

  // The view cannot turn antialiasing on while the settings have it off.
  const isAvailable: boolean = settings.antialiasing !== ERenderAntialiasing.NONE;
  const dlssFinding: Nullable<string> = describeDlssUnavailability(dlss);
  const mode: RenderAntialiasing = toDrawnAntialiasing(drawn.antialiasing, dlss);
  const rayFinding: Nullable<string> = describeRayReconstructionUnavailability(rayReconstruction, isSceneLinear);
  const isRayReconstructed: boolean = !rayFinding && drawn.upscaling.isRayReconstructed;
  const isSharpenable: boolean = isUpscaled || (isOn && isTemporalAntialiasing(mode));
  const isDlss: boolean = isAvailable && mode === ERenderAntialiasing.DLSS;

  const description: string = describeLevelFeatureToggle({
    isAvailable,
    isOn,
    label: "Antialiasing",
    off: "Antialiasing off, every edge as drawn",
    on: `Edges smoothed by ${describeRenderAntialiasing(mode)}`,
  });

  // A section offers its reset only while its values differ from the settings.
  const isAntialiasingSet: boolean = features.antialiasing !== null && features.antialiasing !== settings.antialiasing;
  const isOutputSet: boolean =
    output.resolution !== renderSettingsService.renderResolution ||
    output.scale !== renderSettingsService.renderOutputScale;

  const onAntialiasingReset = useCallback(() => viewService.resetFeatures(["antialiasing"]), [viewService]);
  const onOutputReset = useCallback(() => viewService.resetFeatures(["output"]), [viewService]);

  return (
    <EditorPopoverAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Image quality"}
      description={description}
      icon={<HighQualityIcon />}
      isActive={isOn && isAvailable}
    >
      <EditorPopoverContent label={"Image quality"} isWide>
        <EditorPopoverGroupSection
          label={"Antialiasing"}
          description={isAvailable ? undefined : description}
          isOn={isOn && isAvailable}
          isDisabled={!isAvailable}
          resetLabel={LEVEL_SETTINGS_RESET_LABEL}
          onToggle={toggle}
          onReset={isAntialiasingSet ? onAntialiasingReset : undefined}
        >
          <EditorPopoverChoiceRow
            label={"Mode"}
            options={dlssFinding ? MODE_OPTIONS_WITHOUT_DLSS : MODE_OPTIONS}
            value={mode}
            isDisabled={!isAvailable}
            onChange={(antialiasing: RenderAntialiasing) => viewService.setFeatures({ ...features, antialiasing })}
          />

          {isAvailable && dlssFinding ? <EditorPopoverNote>{dlssFinding}</EditorPopoverNote> : null}
        </EditorPopoverGroupSection>

        <EditorPopoverGroupSection
          label={"Upscaling"}
          resetLabel={LEVEL_SETTINGS_RESET_LABEL}
          onReset={onUpscalingReset}
        >
          <RenderSettingEntry
            settings={RENDER_UPSCALING_SETTINGS}
            name={"scale"}
            group={drawn.upscaling}
            features={drawn}
            onSet={setUpscaling}
          />

          <EditorPopoverSwitchRow
            label={"Ray reconstruction"}
            description={
              isDlss
                ? (rayFinding ??
                  describeRenderSetting(RENDER_UPSCALING_SETTINGS.isRayReconstructed, drawn.upscaling, drawn))
                : "Comes with DLSS, under Antialiasing."
            }
            isChecked={isDlss && isRayReconstructed}
            isDisabled={!isDlss || Boolean(rayFinding)}
            onChange={(next: boolean) => setUpscaling({ isRayReconstructed: next })}
          />

          <EditorPopoverChoiceRow
            label={"Upscaler model"}
            description={RENDER_UPSCALING_SETTINGS.dlssPreset.label}
            options={RENDER_DLSS_PRESET_SHORT_OPTIONS}
            value={dlssPreset}
            isDisabled={!isDlss || isRayReconstructed}
            onChange={(next: RenderDlssPreset) => setUpscaling({ dlssPreset: next })}
          />

          <EditorPopoverChoiceRow
            label={"Denoiser model"}
            description={RENDER_UPSCALING_SETTINGS.rayReconstructionPreset.label}
            options={RENDER_RAY_RECONSTRUCTION_PRESET_OPTIONS}
            value={rayPreset}
            isDisabled={!isDlss || !isRayReconstructed}
            onChange={(next: RenderRayReconstructionPreset) => setUpscaling({ rayReconstructionPreset: next })}
          />

          {isDlss ? (
            <EditorPopoverNote>
              {isRayReconstructed
                ? describeRenderSettingChoice(
                    RENDER_UPSCALING_SETTINGS.rayReconstructionPreset,
                    rayPreset,
                    drawn.upscaling,
                    drawn
                  )
                : describeRenderSettingChoice(RENDER_UPSCALING_SETTINGS.dlssPreset, dlssPreset, drawn.upscaling, drawn)}
            </EditorPopoverNote>
          ) : null}

          <RenderSettingEntry
            settings={RENDER_UPSCALING_SETTINGS}
            name={"sharpening"}
            group={drawn.upscaling}
            features={drawn}
            isDisabled={!isSharpenable}
            onSet={setUpscaling}
          />

          {isSharpenable ? null : (
            <EditorPopoverNote>
              Sharpens only a frame drawn smaller than the viewport or resolved temporally.
            </EditorPopoverNote>
          )}
        </EditorPopoverGroupSection>

        <EditorPopoverGroupSection
          label={"Output"}
          resetLabel={LEVEL_SETTINGS_RESET_LABEL}
          onReset={isOutputSet ? onOutputReset : undefined}
        >
          <EditorPopoverChoiceRow
            label={"Resolution"}
            options={RENDER_RESOLUTION_OPTIONS}
            value={output.resolution}
            onChange={(next: ERenderResolution) => setOutput({ resolution: next })}
          />

          <EditorPopoverSliderRow
            label={"Scale"}
            value={output.scale}
            {...RENDER_OUTPUT_SCALE_LIMITS}
            isDisabled={output.resolution !== ERenderResolution.AUTO}
            format={formatOutputScale}
            onChange={(next: number) => setOutput({ scale: next })}
          />
        </EditorPopoverGroupSection>
      </EditorPopoverContent>
    </EditorPopoverAction>
  );
}
