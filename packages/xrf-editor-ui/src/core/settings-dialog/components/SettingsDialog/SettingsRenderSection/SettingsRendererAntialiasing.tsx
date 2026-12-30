import { useInjection } from "@wirestate/react";
import { ERenderScale, RenderTextureQuality } from "@xrf/ipc/types/xrf-renderer-contract";
import { ChoiceFormRow } from "@xrf/ui/form/choice-row";
import { SliderFormRow } from "@xrf/ui/form/slider-row";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { ReactElement } from "react";

import { RenderSettingRow } from "@/core/render/components/settings/RenderSettingRow";
import { RenderSettingRows } from "@/core/render/components/settings/RenderSettingRows";
import {
  isTemporalAntialiasing,
  RENDER_ANTIALIASING_SETTINGS,
  RENDER_TEXTURE_QUALITY_OPTIONS,
} from "@/core/render/lib/features/image/render-antialiasing-choices";
import {
  formatOutputScale,
  RENDER_OUTPUT_SCALE_LIMITS,
  RENDER_RESOLUTION_OPTIONS,
} from "@/core/render/lib/features/image/render-display-choices";
import { RENDER_UPSCALING_SETTINGS } from "@/core/render/lib/features/image/render-upscaling-choices";
import {
  IRenderFeatureSettings,
  TRenderAntialiasingSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderResolution } from "@/core/render/lib/settings/device/render-resolution";
import { RenderSettingsService } from "@/core/render/services/render-settings";

import { useRendererOverride } from "./use-renderer-override";

/**
 * Output resolution, upscaling, antialiasing and texture settings.
 */
export function SettingsRendererAntialiasing(): ReactElement {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  const features: IRenderFeatureSettings = renderSettingsService.rendererFeatures;

  const onSetUpscaling = useRendererOverride("upscaling");

  return (
    <DetailSection
      title={"Resolution and antialiasing"}
      description={"Output resolution, upscaling quality and edge smoothing."}
    >
      <div className={"mt-4 flex flex-col gap-6"}>
        <ChoiceFormRow
          label={"Output resolution"}
          description={
            "The size every viewport's frame is resolved at before it is fitted. Auto follows the viewport, scaled below."
          }
          options={RENDER_RESOLUTION_OPTIONS}
          value={renderSettingsService.renderResolution}
          onChange={renderSettingsService.setRenderResolution}
        />

        <SliderFormRow
          label={"Output scale"}
          description={
            "Share of the viewport's size the frame is resolved at: below 100% upscales, above supersamples."
          }
          value={renderSettingsService.renderOutputScale}
          {...RENDER_OUTPUT_SCALE_LIMITS}
          isDisabled={renderSettingsService.renderResolution !== ERenderResolution.AUTO}
          format={formatOutputScale}
          onChange={renderSettingsService.setRenderOutputScale}
        />

        <RenderSettingRow
          settings={RENDER_UPSCALING_SETTINGS}
          name={"scale"}
          group={features.upscaling}
          features={features}
          onSet={onSetUpscaling}
        />

        <RenderSettingRows
          settings={RENDER_ANTIALIASING_SETTINGS}
          names={["antialiasing", "textureFiltering"]}
          group={features}
          features={features}
          onSet={(part: Partial<TRenderAntialiasingSettings>) => renderSettingsService.setRendererOverrides(part)}
        />

        <ChoiceFormRow
          label={"Texture quality"}
          description={
            "Largest size textures are loaded at; a change loads those it touches again. " +
            "Lightmaps and terrain masks keep theirs."
          }
          options={RENDER_TEXTURE_QUALITY_OPTIONS}
          value={features.textureQuality}
          onChange={(textureQuality: RenderTextureQuality) =>
            renderSettingsService.setRendererOverrides({ textureQuality })
          }
        />

        <RenderSettingRows
          settings={RENDER_UPSCALING_SETTINGS}
          names={["dlssPreset", "rayReconstructionPreset", "isRayReconstructed"]}
          group={features.upscaling}
          features={features}
          onSet={onSetUpscaling}
        />

        <RenderSettingRow
          settings={RENDER_UPSCALING_SETTINGS}
          name={"sharpening"}
          group={features.upscaling}
          features={features}
          isDisabled={
            !isTemporalAntialiasing(features.antialiasing) &&
            features.upscaling.scale === ERenderScale.NATIVE &&
            renderSettingsService.renderResolution === ERenderResolution.AUTO &&
            renderSettingsService.renderOutputScale >= 1
          }
          onSet={onSetUpscaling}
        />
      </div>
    </DetailSection>
  );
}
