import { useInjection } from "@wirestate/react";
import { useCallback } from "react";

import { IRenderFeatureOverrides } from "@/core/render/lib/settings/choice/render-feature-overrides";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RenderSettingsService } from "@/core/render/services/render-settings";

/**
 * Returns a setter that overrides part of a renderer feature group, keeping the rest.
 *
 * @param key - Feature group to override.
 * @returns The setter.
 */
export function useRendererOverride<K extends keyof IRenderFeatureSettings>(
  key: K
): (part: NonNullable<IRenderFeatureOverrides[K]>) => void {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  return useCallback(
    (part: NonNullable<IRenderFeatureOverrides[K]>) => {
      const overrides: IRenderFeatureOverrides = {};

      overrides[key] = part;
      renderSettingsService.setRendererOverrides(overrides);
    },
    [key, renderSettingsService]
  );
}
