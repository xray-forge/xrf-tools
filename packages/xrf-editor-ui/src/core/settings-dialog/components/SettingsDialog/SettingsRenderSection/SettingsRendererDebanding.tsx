import { useInjection } from "@wirestate/react";
import { ERenderDebandingMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { ReactElement } from "react";

import { RENDER_DEBANDING_SETTINGS } from "@/core/render/lib/features/image/render-debanding-choices";
import { describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import {
  IRenderFeatureSettings,
  TRenderDebandingSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RenderSettingsService } from "@/core/render/services/render-settings";

import { useRendererOverride } from "./use-renderer-override";

/**
 * Setting that smooths the sky's colour bands.
 */
export function SettingsRendererDebanding(): ReactElement {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  const features: IRenderFeatureSettings = renderSettingsService.rendererFeatures;
  const debanding: TRenderDebandingSettings = features.debanding;

  const onSet = useRendererOverride("debanding");

  return (
    <DetailSection title={"Debanding"} description={"Smooths the colour bands in the sky's gradients."}>
      <div className={"mt-4 flex flex-col gap-6"}>
        <CheckboxFormRow
          label={RENDER_DEBANDING_SETTINGS.mode.label}
          description={describeRenderSettingChoice(RENDER_DEBANDING_SETTINGS.mode, debanding.mode, debanding, features)}
          isChecked={debanding.mode === ERenderDebandingMode.SMOOTHED}
          onChange={(isOn: boolean) => onSet({ mode: isOn ? ERenderDebandingMode.SMOOTHED : ERenderDebandingMode.OFF })}
        />
      </div>
    </DetailSection>
  );
}
