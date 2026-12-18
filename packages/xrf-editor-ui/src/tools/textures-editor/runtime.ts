import { Container } from "@wirestate/core";

import { AssetService } from "@/core/assets/services";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { TextureRenderService } from "@/core/textures/services/texture-render";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureSurfaceService } from "@/core/textures/services/texture-surface";
import { TextureViewService } from "@/core/textures/services/texture-view";
import { IContainerDefinition } from "@/lib/container/container-definition";
import { TextureBumpService } from "@/tools/textures-editor/services/texture-bump";
import { TextureDescriptorService } from "@/tools/textures-editor/services/texture-descriptor";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";
import { TextureEncodingService } from "@/tools/textures-editor/services/texture-encoding";
import { TextureSaveService } from "@/tools/textures-editor/services/texture-save";
import { TextureSaveAsService } from "@/tools/textures-editor/services/texture-save-as";

export const container: IContainerDefinition = {
  // No catalog service: this tool opens one file and never lists a root. `AssetService` owns the object URL the
  // decoded texture is shown through, so the preview cannot resolve without it.
  bindings: [
    AssetService,
    TextureSelectionService,
    TextureSurfaceService,
    TextureViewService,
    NativeViewportService,
    TextureRenderService,
    { token: NATIVE_VIEWPORT_BEHAVIORS, factory: (container: Container) => [container.get(TextureRenderService)] },
    TextureDocumentService,
    TextureDescriptorService,
    TextureEncodingService,
    TextureSaveService,
    TextureBumpService,
    TextureSaveAsService,
  ],
};

export { TexturesEditorTool as Component } from "./TexturesEditorTool";
