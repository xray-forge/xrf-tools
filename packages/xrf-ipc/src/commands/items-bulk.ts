// Auto-generated rust bindings. Do not edit it manually.

import { IBulkCall } from "#/bulk/bulk-call";
import { IIpcBulkRouteSignature } from "#/signature";
import { ItemRequest } from "#/types/xrf-editor-items";
import { IconRenderConfig } from "#/types/xrf-icon-renderer";

/** Every bulk route of the `items` plugin, as the transport serves it. */
export enum EItemsBulkRoute {
  DRAW_ICON = "items/draw_icon",
}

/** Routes answering with bytes over the loopback transport, which Specta never sees. */
export const itemsBulkRoutes = {
  drawIcon: (item: ItemRequest, render: IconRenderConfig, density: number): IBulkCall => ({
    args: { item, render, density },
    route: EItemsBulkRoute.DRAW_ICON,
  }),
};

/** What each bulk route of the `items` plugin takes, keyed by its route. */
export interface IItemsBulkRouteSignatures {
  [EItemsBulkRoute.DRAW_ICON]: IIpcBulkRouteSignature<typeof itemsBulkRoutes.drawIcon, ["item", "render", "density"]>;
}
