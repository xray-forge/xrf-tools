// Auto-generated rust bindings. Do not edit it manually.

import { IBulkCall } from "#/bulk/bulk-call";
import { IIpcBulkRouteSignature } from "#/signature";
import { AssetSource } from "#/types/xrf-editor-core";
import { TextureContent } from "#/types/xrf-editor-textures";
import { SessionId } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";

/** Every bulk route of the `textures` plugin, as the transport serves it. */
export enum ETexturesBulkRoute {
  READ_CONTENT = "textures/read_content",
  READ_TEXELS = "textures/read_texels",
}

/** Routes answering with bytes over the loopback transport, which Specta never sees. */
export const texturesBulkRoutes = {
  readContent: (documentId: SessionId, content: TextureContent): IBulkCall => ({
    args: { documentId, content },
    route: ETexturesBulkRoute.READ_CONTENT,
  }),
  readTexels: (roots: XrayRoots, source: AssetSource): IBulkCall => ({
    args: { roots, source },
    route: ETexturesBulkRoute.READ_TEXELS,
  }),
};

/** What each bulk route of the `textures` plugin takes, keyed by its route. */
export interface ITexturesBulkRouteSignatures {
  [ETexturesBulkRoute.READ_CONTENT]: IIpcBulkRouteSignature<
    typeof texturesBulkRoutes.readContent,
    ["documentId", "content"]
  >;
  [ETexturesBulkRoute.READ_TEXELS]: IIpcBulkRouteSignature<typeof texturesBulkRoutes.readTexels, ["roots", "source"]>;
}
