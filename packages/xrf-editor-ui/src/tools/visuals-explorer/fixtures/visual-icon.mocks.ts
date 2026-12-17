import { Container } from "@wirestate/core";

import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";
import { VisualRenderService } from "@/core/visuals/services/visual-render";
import { VisualViewService } from "@/core/visuals/services/visual-view";
import { mockContainer } from "@/fixtures/utils/container";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";
import { VisualsService } from "@/tools/visuals-explorer/services/visuals";

/** @returns A container binding what the explorer makes an icon with, as its runtime does. */
export function mockVisualIconContainer(): Container {
  return mockContainer([
    VisualLoadService,
    VisualMotionService,
    VisualsService,
    VisualViewService,
    NativeViewportService,
    VisualRenderService,
    VisualIconService,
    {
      factory: (bound: Container) => [bound.get(VisualRenderService), bound.get(VisualIconService)],
      token: NATIVE_VIEWPORT_BEHAVIORS,
    },
    { factory: (bound: Container) => bound.get(VisualsService), token: VISUAL_RENDER_SOURCE },
  ]);
}
