// Auto-generated rust bindings. Do not edit it manually.

import { IBulkCall } from "#/bulk/bulk-call";
import { IIpcBulkRouteSignature } from "#/signature";
import { SessionId } from "#/types/xrf-session";

/** Every bulk route of the `sprite-equipment` plugin, as the transport serves it. */
export enum ESpriteEquipmentBulkRoute {
  READ_DRAFT = "sprite-equipment/read_draft",
  READ_PREVIEW = "sprite-equipment/read_preview",
}

/** Routes answering with bytes over the loopback transport, which Specta never sees. */
export const spriteEquipmentBulkRoutes = {
  readDraft: (sessionId: SessionId): IBulkCall => ({
    args: { sessionId },
    route: ESpriteEquipmentBulkRoute.READ_DRAFT,
  }),
  readPreview: (sessionId: SessionId): IBulkCall => ({
    args: { sessionId },
    route: ESpriteEquipmentBulkRoute.READ_PREVIEW,
  }),
};

/** What each bulk route of the `sprite-equipment` plugin takes, keyed by its route. */
export interface ISpriteEquipmentBulkRouteSignatures {
  [ESpriteEquipmentBulkRoute.READ_DRAFT]: IIpcBulkRouteSignature<
    typeof spriteEquipmentBulkRoutes.readDraft,
    ["sessionId"]
  >;
  [ESpriteEquipmentBulkRoute.READ_PREVIEW]: IIpcBulkRouteSignature<
    typeof spriteEquipmentBulkRoutes.readPreview,
    ["sessionId"]
  >;
}
