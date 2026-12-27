import { useInjection } from "@wirestate/react";
import { ERenderIndirectLightMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { ReactElement } from "react";

import { RenderSettingRows } from "@/core/render/components/settings/RenderSettingRows";
import { describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import { RENDER_INDIRECT_LIGHT_SETTINGS } from "@/core/render/lib/features/tracing/render-indirect-light-choices";
import {
  IRenderFeatureSettings,
  TRenderIndirectLightSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RenderSettingsService } from "@/core/render/services/render-settings";

import { useRendererOverride } from "./use-renderer-override";

/**
 * Settings of the light that surfaces bounce onto each other: on or off, intensity and radius.
 */
export function SettingsRendererIndirectLight(): ReactElement {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  const features: IRenderFeatureSettings = renderSettingsService.rendererFeatures;
  const indirectLight: TRenderIndirectLightSettings = features.indirectLight;

  const onSet = useRendererOverride("indirectLight");

  return (
    <DetailSection title={"Indirect light"} description={"Light the surfaces bounce onto each other."}>
      <div className={"mt-4 flex flex-col gap-6"}>
        <CheckboxFormRow
          label={RENDER_INDIRECT_LIGHT_SETTINGS.mode.label}
          description={describeRenderSettingChoice(
            RENDER_INDIRECT_LIGHT_SETTINGS.mode,
            indirectLight.mode,
            indirectLight,
            features
          )}
          isChecked={indirectLight.mode === ERenderIndirectLightMode.SCREEN_SPACE}
          onChange={(isOn: boolean) =>
            onSet({ mode: isOn ? ERenderIndirectLightMode.SCREEN_SPACE : ERenderIndirectLightMode.AMBIENT })
          }
        />

        <RenderSettingRows
          settings={RENDER_INDIRECT_LIGHT_SETTINGS}
          names={["intensity", "radius", "steps"]}
          group={indirectLight}
          features={features}
          onSet={onSet}
        />
      </div>
    </DetailSection>
  );
}
