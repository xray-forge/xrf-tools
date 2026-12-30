import { Container } from "@wirestate/core";

import { AssetService } from "@/core/assets/services";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";
import { VisualRenderService } from "@/core/visuals/services/visual-render";
import { VisualViewService } from "@/core/visuals/services/visual-view";
import { mockContainer } from "@/fixtures/utils/container";
import { VisualIconService } from "@/tools/xray-visuals-explorer/services/visual-icon";
import { VisualItemPicturesService } from "@/tools/xray-visuals-explorer/services/visual-item-pictures";
import { VisualItemsService } from "@/tools/xray-visuals-explorer/services/visual-items";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";
import { VisualsBrowseService } from "@/tools/xray-visuals-explorer/services/visuals-browse";

/**
 * Creates a container with the services that make an icon, bound as the explorer binds them.
 */
export function mockVisualIconContainer(): Container {
  return mockContainer([
    AssetService,
    VisualLoadService,
    VisualMotionService,
    VisualsService,
    VisualViewService,
    NativeViewportService,
    VisualRenderService,
    VisualIconService,
    VisualsBrowseService,
    VisualItemPicturesService,
    VisualItemsService,
    {
      factory: (bound: Container) => [bound.get(VisualRenderService), bound.get(VisualIconService)],
      token: NATIVE_VIEWPORT_BEHAVIORS,
    },
    { factory: (bound: Container) => bound.get(VisualsService), token: VISUAL_RENDER_SOURCE },
  ]);
}
