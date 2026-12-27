import { useInjection } from "@wirestate/react";
import { ERenderRainDropsMode } from "@xrf/ipc/types/xrf-renderer-contract";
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
 * Falling rain settings: the game's streaks or refractive drops, and their rings on water.
 */
export function SettingsRendererRainDrops(): ReactElement {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  const features: IRenderFeatureSettings = renderSettingsService.rendererFeatures;
  const rain: TRenderRainSettings = features.rain;

  const onSet = useRendererOverride("rain");

  return (
    <DetailSection title={"Rain"} description={"How the rain falls."}>
      <div className={"mt-4 flex flex-col gap-6"}>
        <CheckboxFormRow
          label={RENDER_RAIN_SETTINGS.drops.label}
          description={describeRenderSettingChoice(RENDER_RAIN_SETTINGS.drops, rain.drops, rain, features)}
          isChecked={rain.drops === ERenderRainDropsMode.REFRACTIVE_DROPS}
          onChange={(isOn: boolean) =>
            onSet({ drops: isOn ? ERenderRainDropsMode.REFRACTIVE_DROPS : ERenderRainDropsMode.STREAKS })
          }
        />

        <RenderSettingRows
          settings={RENDER_RAIN_SETTINGS}
          names={["dropSquare", "ringDistance", "ringStrength", "ringSize"]}
          group={rain}
          features={features}
          onSet={onSet}
        />
      </div>
    </DetailSection>
  );
}
