import { Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, RefObservable } from "@wirestate/mobx";
import { RenderObjectCapture } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { IRenderLighting } from "@/core/render/lib/lighting/render-lighting";
import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";
import { DEFAULT_VISUAL_PREVIEW_VIEW_OPTIONS, IVisualPreviewViewOptions } from "@/core/visuals/lib/scene";
import { DEFAULT_VISUAL_LIGHTING } from "@/core/visuals/lib/scene/visual-lighting";

/**
 * View settings of the visual preview, set in the toolbar.
 */
@Injectable()
export class VisualViewService {
  /** View toggles of the toolbar. */
  @RefObservable()
  public options: IVisualPreviewViewOptions = DEFAULT_VISUAL_PREVIEW_VIEW_OPTIONS;

  /** Preview lighting, which the model does not define. */
  @RefObservable()
  public lighting: IRenderLighting = DEFAULT_VISUAL_LIGHTING;

  /** Position in each submesh's collapse chain, from `0` for full detail to `1` for the coarsest. */
  @RefObservable()
  public detail: number = 0;

  /**
   * Picture the model is shown live as, with its own rotation and light, or null for the normal view.
   */
  @RefObservable()
  public object: Nullable<RenderObjectCapture> = null;

  /** Backdrop of the picture. */
  @RefObservable()
  public objectBackdrop: EPictureBackdrop = EPictureBackdrop.DARK;

  @BoundAction()
  public setOptions(options: IVisualPreviewViewOptions): void {
    this.options = options;
  }

  @BoundAction()
  public setLighting(lighting: IRenderLighting): void {
    this.lighting = lighting;
  }

  @BoundAction()
  public setDetail(detail: number): void {
    this.detail = detail;
  }

  @BoundAction()
  public setObject(object: Nullable<RenderObjectCapture>): void {
    this.object = object;
  }

  @BoundAction()
  public setObjectBackdrop(backdrop: EPictureBackdrop): void {
    this.objectBackdrop = backdrop;
  }

  /**
   * Resets the view to its defaults when the tool deactivates, except the picture backdrop.
   */
  @OnDeactivation()
  @BoundAction()
  public clear(): void {
    this.options = DEFAULT_VISUAL_PREVIEW_VIEW_OPTIONS;
    this.lighting = DEFAULT_VISUAL_LIGHTING;
    this.detail = 0;
    this.object = null;
  }
}
