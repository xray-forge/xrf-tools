import { useInjection } from "@wirestate/react";
import { useMemo } from "react";

import {
  ILevelFeatureOptions,
  TLevelOutputOptions,
  toLevelOutput,
} from "@/core/level/lib/features/level-feature-options";
import { LevelDrawingService } from "@/core/level/services/level-drawing";
import { LevelViewService } from "@/core/level/services/level-view";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderResolution } from "@/core/render/lib/settings/device/render-resolution";
import { RenderSettingsService } from "@/core/render/services/render-settings";

/**
 * Render features of a view, with the settings and overrides they resolve from.
 */
export interface ILevelRenderFeatures {
  /** Features from the settings, shared by every viewport. */
  settings: IRenderFeatureSettings;
  /** Overrides of this view. */
  features: ILevelFeatureOptions;
  /**
   * Resolved features, as drawn with every toolbar toggle on.
   *
   * Outside dev mode, a dev light level is replaced by the authored one (`LevelRenderDrawing.features`).
   */
  drawn: IRenderFeatureSettings;
  /** Resolved output resolution and scale. */
  output: Required<TLevelOutputOptions>;
}

/**
 * Returns the render features of the current view for popovers to show and change.
 */
export function useLevelRenderFeatures(): ILevelRenderFeatures {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);
  const viewService: LevelViewService = useInjection(LevelViewService);
  const drawingService: LevelDrawingService = useInjection(LevelDrawingService);

  const settings: IRenderFeatureSettings = renderSettingsService.rendererFeatures;
  const features: ILevelFeatureOptions = viewService.features;
  const resolution: ERenderResolution = renderSettingsService.renderResolution;
  const scale: number = renderSettingsService.renderOutputScale;
  const drawn: IRenderFeatureSettings = drawingService.features;
  const output: Required<TLevelOutputOptions> = useMemo(
    () => toLevelOutput(features.output, resolution, scale),
    [features.output, resolution, scale]
  );

  return { drawn, features, output, settings };
}
