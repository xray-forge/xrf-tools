import { ISliderReferenceSource, SliderReferenceContext } from "@xrf/ui/form/reference-slider";
import { ReactElement, ReactNode, useMemo } from "react";

import { IIconSettings } from "@/core/icons/lib/icon-settings";
import { readRenderFeatureNumber, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";

interface IIconSettingsReferenceProps {
  /** Default each slider marks and resets to. */
  defaults: IIconSettings;
  children: ReactNode;
}

/**
 * Provides the default value of every icon settings slider below it.
 */
export function IconSettingsReference({ defaults, children }: IIconSettingsReferenceProps): ReactElement {
  const reference: ISliderReferenceSource = useMemo(
    () => ({
      label: "default",
      resolve: (path: TRenderFeaturePath) => readRenderFeatureNumber(defaults, path),
    }),
    [defaults]
  );

  return <SliderReferenceContext.Provider value={reference}>{children}</SliderReferenceContext.Provider>;
}
