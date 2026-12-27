import { useInjection } from "@wirestate/react";
import { ERenderRainMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { ReactElement } from "react";

import { RenderSettingRows } from "@/core/render/components/settings/RenderSettingRows";
import { describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import { RENDER_RAIN_SETTINGS } from "@/core/render/lib/features/world/render-rain-choices";
import { IRenderFeatureSettings, TRenderRainSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RenderSettingsService } from "@/core/render/services/render-settings";

import { useRendererOverride } from "./use-renderer-override";

/**
 * Puddle settings: on or off, amount, reflections, ripples, and whether they fill relief.
 */
export function SettingsRendererPuddles(): ReactElement {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  const features: IRenderFeatureSettings = renderSettingsService.rendererFeatures;
  const rain: TRenderRainSettings = features.rain;

  const onSet = useRendererOverride("rain");

  return (
    <DetailSection title={"Puddles"} description={"Water gathering on flat ground while it rains."}>
      <div className={"mt-4 flex flex-col gap-6"}>
        <CheckboxFormRow
          label={RENDER_RAIN_SETTINGS.mode.label}
          description={describeRenderSettingChoice(RENDER_RAIN_SETTINGS.mode, rain.mode, rain, features)}
          isChecked={rain.mode === ERenderRainMode.PUDDLES}
          onChange={(isOn: boolean) => onSet({ mode: isOn ? ERenderRainMode.PUDDLES : ERenderRainMode.WET_SURFACES })}
        />

        <RenderSettingRows
          settings={RENDER_RAIN_SETTINGS}
          names={["puddles", "reflectivity", "distance", "ripples", "pace", "isReliefFlooded"]}
          group={rain}
          features={features}
          onSet={onSet}
        />
      </div>
    </DetailSection>
  );
}
