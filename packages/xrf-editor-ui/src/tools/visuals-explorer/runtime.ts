import { Container } from "@wirestate/core";

import { AssetService } from "@/core/assets/services";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { VISUAL_INSPECTION } from "@/core/visuals/components/panels/visual-inspection";
import { VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";
import { VisualRenderService } from "@/core/visuals/services/visual-render";
import { VisualViewService } from "@/core/visuals/services/visual-view";
import { IContainerDefinition } from "@/lib/container/container-definition";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";
import { VisualItemPicturesService } from "@/tools/visuals-explorer/services/visual-item-pictures";
import { VisualItemsService } from "@/tools/visuals-explorer/services/visual-items";
import { VisualsService } from "@/tools/visuals-explorer/services/visuals";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

export { VisualsExplorerTool as Component } from "./VisualsExplorerTool";

export const container: IContainerDefinition = {
  bindings: [
    AssetService,
    VisualLoadService,
    VisualMotionService,
    VisualsService,
    VisualsBrowseService,
    VisualViewService,
    NativeViewportService,
    VisualRenderService,
    VisualIconService,
    VisualItemPicturesService,
    VisualItemsService,
    {
      token: NATIVE_VIEWPORT_BEHAVIORS,
      factory: (container: Container) => [container.get(VisualRenderService), container.get(VisualIconService)],
    },
    // Names which service the shared inspection panels read, which is the one thing a tool has to
    // say about them.
    { token: VISUAL_INSPECTION, factory: (container: Container) => container.get(VisualsService) },
    // And which one the viewport draws: the same service, which also says how the picked motion poses it.
    { token: VISUAL_RENDER_SOURCE, factory: (container: Container) => container.get(VisualsService) },
  ],
};
