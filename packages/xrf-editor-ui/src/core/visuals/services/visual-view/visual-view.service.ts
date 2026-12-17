import { Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, RefObservable } from "@wirestate/mobx";
import { RenderObjectCapture } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { IRenderLighting } from "@/core/render/lib/lighting/render-lighting";
import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";
import { DEFAULT_VISUAL_PREVIEW_VIEW_OPTIONS, IVisualPreviewViewOptions } from "@/core/visuals/lib/scene";
import { DEFAULT_VISUAL_LIGHTING } from "@/core/visuals/lib/scene/visual-lighting";

/**
 * How a visual is looked at: what the toolbar has switched on, rather than what the model is.
 */
@Injectable()
export class VisualViewService {
  /** What the toolbar has switched on. */
  @RefObservable()
  public options: IVisualPreviewViewOptions = DEFAULT_VISUAL_PREVIEW_VIEW_OPTIONS;

  /** What the model is lit by, which is the viewer's own answer rather than anything the model carries. */
  @RefObservable()
  public lighting: IRenderLighting = DEFAULT_VISUAL_LIGHTING;

  /** How far down each submesh's collapse chain to draw, `0` being full detail and `1` the coarsest. */
  @RefObservable()
  public detail: number = 0;

  /**
   * The picture the model is shown live as, its turn and light in place of the camera's and the toolbar's; null for the
   * viewer's own view.
   */
  @RefObservable()
  public object: Nullable<RenderObjectCapture> = null;

  /** What that picture is judged against. */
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

  /** Back to the defaults, so a visual opened again does not inherit the last one's toggles. */
  @OnDeactivation()
  @BoundAction()
  public clear(): void {
    this.options = DEFAULT_VISUAL_PREVIEW_VIEW_OPTIONS;
    this.lighting = DEFAULT_VISUAL_LIGHTING;
    this.detail = 0;
    this.object = null;
  }
}
