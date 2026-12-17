import { ISliderReferenceSource, SliderReferenceContext } from "@xrf/ui/form/reference-slider";
import { ReactElement, ReactNode, useMemo } from "react";

import { IIconSettings } from "@/core/icons/lib/icon-settings";
import { readRenderFeatureNumber, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";

interface IIconSettingsReferenceProps {
  /** What each value is marked by and goes back to. */
  defaults: IIconSettings;
  children: ReactNode;
}

/**
 * Marks every slider of an icon's settings below by its default, which it goes back to.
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
