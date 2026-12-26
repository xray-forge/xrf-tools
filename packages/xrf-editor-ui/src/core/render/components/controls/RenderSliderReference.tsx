import { useInjection } from "@wirestate/react";
import { ISliderReferenceSource, SliderReferenceContext } from "@xrf/ui/form/reference-slider";
import { ReactElement, ReactNode, useMemo } from "react";

import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { describeRenderPreset, RENDER_PRESETS } from "@/core/render/lib/settings/choice/render-preset";
import { ERenderSliderReferenceSource } from "@/core/render/lib/settings/choice/render-slider-reference-source";
import { readRenderFeatureNumber, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";
import { RenderSettingsService } from "@/core/render/services/render-settings";

export interface IRenderSliderReferenceProps {
  source: ERenderSliderReferenceSource;
  children: ReactNode;
}

/**
 * Provider of the reference values that the feature sliders inside it are measured by.
 */
export function RenderSliderReference({ source, children }: IRenderSliderReferenceProps): ReactElement {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  const { preset } = renderSettingsService.rendererChoice;
  const isSettings: boolean = source === ERenderSliderReferenceSource.SETTINGS;
  const features: IRenderFeatureSettings = isSettings ? renderSettingsService.rendererFeatures : RENDER_PRESETS[preset];
  const label: string = isSettings ? "Settings" : `${describeRenderPreset(preset)} preset`;

  const value: ISliderReferenceSource = useMemo(
    () => ({ label, resolve: (path: TRenderFeaturePath) => readRenderFeatureNumber(features, path) }),
    [features, label]
  );

  return <SliderReferenceContext.Provider value={value}>{children}</SliderReferenceContext.Provider>;
}
