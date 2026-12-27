import { useInjection } from "@wirestate/react";
import { ChoiceFormRow } from "@xrf/ui/form/choice-row";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { ReactElement } from "react";

import { RenderSettingRows } from "@/core/render/components/settings/RenderSettingRows";
import {
  RENDER_SHADOW_CASCADE_OPTIONS,
  RENDER_SHADOW_RESOLUTION_OPTIONS,
  RENDER_SHADOW_SETTINGS,
  RENDER_SHADOW_SWAY_RATE_OPTIONS,
  toShadowSwayRates,
} from "@/core/render/lib/features/lighting/render-shadow-choices";
import { describeRenderSetting } from "@/core/render/lib/features/render-setting";
import { RENDER_SHADOW_CASCADE_WIDTHS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import {
  IRenderFeatureSettings,
  TRenderShadowSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RenderSettingsService } from "@/core/render/services/render-settings";

import { useRendererOverride } from "./use-renderer-override";

/**
 * Sun shadow settings: the cascades, their resolution, filtering and update rates.
 */
export function SettingsRendererShadows(): ReactElement {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  const features: IRenderFeatureSettings = renderSettingsService.rendererFeatures;
  const shadows: TRenderShadowSettings = features.shadows;

  const onSet = useRendererOverride("shadows");

  return (
    <DetailSection
      title={"Sun shadows"}
      description={"Cascaded shadow maps. The game uses three cascades at 2048 texels."}
    >
      <div className={"mt-4 flex flex-col gap-6"}>
        <RenderSettingRows
          settings={RENDER_SHADOW_SETTINGS}
          names={["isEnabled"]}
          group={shadows}
          features={features}
          onSet={onSet}
        />

        <ChoiceFormRow
          label={RENDER_SHADOW_SETTINGS.cascades.label}
          description={describeRenderSetting(RENDER_SHADOW_SETTINGS.cascades, shadows, features)}
          options={RENDER_SHADOW_CASCADE_OPTIONS}
          value={String(shadows.cascades.length)}
          onChange={(count: string) => onSet({ cascades: RENDER_SHADOW_CASCADE_WIDTHS.slice(0, Number(count)) })}
        />

        <ChoiceFormRow
          label={RENDER_SHADOW_SETTINGS.resolution.label}
          description={describeRenderSetting(RENDER_SHADOW_SETTINGS.resolution, shadows, features)}
          options={RENDER_SHADOW_RESOLUTION_OPTIONS}
          value={String(shadows.resolution)}
          onChange={(resolution: string) => onSet({ resolution: Number(resolution) })}
        />

        <RenderSettingRows
          settings={RENDER_SHADOW_SETTINGS}
          names={["filter", "bias", "blend", "isStaggered"]}
          group={shadows}
          features={features}
          onSet={onSet}
        />

        <ChoiceFormRow
          label={RENDER_SHADOW_SETTINGS.swayRates.label}
          description={describeRenderSetting(RENDER_SHADOW_SETTINGS.swayRates, shadows, features)}
          options={RENDER_SHADOW_SWAY_RATE_OPTIONS}
          value={String(shadows.swayRates[0])}
          onChange={(rate: string) => onSet({ swayRates: toShadowSwayRates(Number(rate)) })}
        />

        <RenderSettingRows
          settings={RENDER_SHADOW_SETTINGS}
          names={["swayCascades", "sunRate"]}
          group={shadows}
          features={features}
          onSet={onSet}
        />
      </div>
    </DetailSection>
  );
}
