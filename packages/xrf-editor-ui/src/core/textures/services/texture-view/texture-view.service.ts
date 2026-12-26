import { Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, RefObservable } from "@wirestate/mobx";

import { IRenderLighting } from "@/core/render/lib/lighting/render-lighting";
import { DEFAULT_TEXTURE_LIGHTING } from "@/core/textures/lib/texture-lighting";
import { DEFAULT_TEXTURE_PREVIEW_OPTIONS, ITexturePreviewOptions } from "@/core/textures/lib/texture-preview";

/**
 * Holds the preview options and the light of a texture tool.
 */
@Injectable()
export class TextureViewService {
  /** Options the toolbar sets. */
  @RefObservable()
  public options: ITexturePreviewOptions = DEFAULT_TEXTURE_PREVIEW_OPTIONS;

  /** Light of the lit body, set by the toolbar and by a drag over the body. */
  @RefObservable()
  public lighting: IRenderLighting = DEFAULT_TEXTURE_LIGHTING;

  @BoundAction()
  public setOptions(options: ITexturePreviewOptions): void {
    this.options = options;
  }

  @BoundAction()
  public setLighting(lighting: IRenderLighting): void {
    this.lighting = lighting;
  }

  /**
   * Resets both to their defaults, so a reopened tool does not inherit earlier options.
   */
  @OnDeactivation()
  @BoundAction()
  public clear(): void {
    this.options = DEFAULT_TEXTURE_PREVIEW_OPTIONS;
    this.lighting = DEFAULT_TEXTURE_LIGHTING;
  }
}
