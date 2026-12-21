// Auto-generated rust bindings. Do not edit it manually.

import { IBulkCall } from "#/bulk/bulk-call";
import { IIpcBulkRouteSignature } from "#/signature";
import { ContentId } from "#/types/xrf-editor-core";
import { SessionId } from "#/types/xrf-session";

/** Every bulk route of the `sprite-equipment` plugin, as the transport serves it. */
export enum ESpriteEquipmentBulkRoute {
  READ_DRAFT_IMAGE = "sprite-equipment/read_draft_image",
  READ_PASTED_PICTURE = "sprite-equipment/read_pasted_picture",
  READ_PREVIEW = "sprite-equipment/read_preview",
}

/** Routes answering with bytes over the loopback transport, which Specta never sees. */
export const spriteEquipmentBulkRoutes = {
  readDraftImage: (sessionId: SessionId, imageId: ContentId): IBulkCall => ({
    args: { sessionId, imageId },
    route: ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE,
  }),
  readPastedPicture: (sessionId: SessionId): IBulkCall => ({
    args: { sessionId },
    route: ESpriteEquipmentBulkRoute.READ_PASTED_PICTURE,
  }),
  readPreview: (sessionId: SessionId): IBulkCall => ({
    args: { sessionId },
    route: ESpriteEquipmentBulkRoute.READ_PREVIEW,
  }),
};

/** What each bulk route of the `sprite-equipment` plugin takes, keyed by its route. */
export interface ISpriteEquipmentBulkRouteSignatures {
  [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: IIpcBulkRouteSignature<
    typeof spriteEquipmentBulkRoutes.readDraftImage,
    ["sessionId", "imageId"]
  >;
  [ESpriteEquipmentBulkRoute.READ_PASTED_PICTURE]: IIpcBulkRouteSignature<
    typeof spriteEquipmentBulkRoutes.readPastedPicture,
    ["sessionId"]
  >;
  [ESpriteEquipmentBulkRoute.READ_PREVIEW]: IIpcBulkRouteSignature<
    typeof spriteEquipmentBulkRoutes.readPreview,
    ["sessionId"]
  >;
}
