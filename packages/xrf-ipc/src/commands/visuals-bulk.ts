// Auto-generated rust bindings. Do not edit it manually.

import { IBulkCall } from "#/bulk/bulk-call";
import { IIpcBulkRouteSignature } from "#/signature";
import { RenderObjectCapture, RenderViewportId } from "#/types/xrf-renderer-contract";

/** Every bulk route of the `visuals` plugin, as the transport serves it. */
export enum EVisualsBulkRoute {
  CAPTURE_ICON = "visuals/capture_icon",
}

/** Routes answering with bytes over the loopback transport, which Specta never sees. */
export const visualsBulkRoutes = {
  captureIcon: (viewport: RenderViewportId, capture: RenderObjectCapture): IBulkCall => ({
    args: { viewport, capture },
    route: EVisualsBulkRoute.CAPTURE_ICON,
  }),
};

/** What each bulk route of the `visuals` plugin takes, keyed by its route. */
export interface IVisualsBulkRouteSignatures {
  [EVisualsBulkRoute.CAPTURE_ICON]: IIpcBulkRouteSignature<
    typeof visualsBulkRoutes.captureIcon,
    ["viewport", "capture"]
  >;
}
