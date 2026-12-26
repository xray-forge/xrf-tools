import { Container } from "@wirestate/core";

import { AssetService } from "@/core/assets/services";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { TextureRenderService } from "@/core/textures/services/texture-render";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureSurfaceService } from "@/core/textures/services/texture-surface";
import { TextureViewService } from "@/core/textures/services/texture-view";
import { IContainerDefinition } from "@/lib/container/container-definition";
import { TextureCatalogService } from "@/tools/textures-explorer/services/texture-catalog.service";

export const container: IContainerDefinition = {
  // `AssetService` holds the object URL of the decoded texture, so the preview needs it.
  bindings: [
    AssetService,
    TextureSelectionService,
    TextureCatalogService,
    TextureSurfaceService,
    TextureViewService,
    NativeViewportService,
    TextureRenderService,
    { token: NATIVE_VIEWPORT_BEHAVIORS, factory: (container: Container) => [container.get(TextureRenderService)] },
  ],
};

export { TexturesExplorerTool as Component } from "./TexturesExplorerTool";
