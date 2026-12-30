// Auto-generated rust bindings. Do not edit it manually.

import { IArchivesCommandSignatures } from "#/commands/archives";
import { IArchivesBulkRouteSignatures } from "#/commands/archives-bulk";
import { IAssetsCommandSignatures } from "#/commands/assets";
import { IAssetsBulkRouteSignatures } from "#/commands/assets-bulk";
import { IAudioCommandSignatures } from "#/commands/audio";
import { IConfigsCommandSignatures } from "#/commands/configs";
import { IDialogsCommandSignatures } from "#/commands/dialogs";
import { IExternsCommandSignatures } from "#/commands/externs";
import { IItemsCommandSignatures } from "#/commands/items";
import { IItemsBulkRouteSignatures } from "#/commands/items-bulk";
import { IJobsCommandSignatures } from "#/commands/jobs";
import { ILevelsCommandSignatures } from "#/commands/levels";
import { ILevelsBulkRouteSignatures } from "#/commands/levels-bulk";
import { IRenderCommandSignatures } from "#/commands/render";
import { ISessionsCommandSignatures } from "#/commands/sessions";
import { ISpriteEquipmentCommandSignatures } from "#/commands/sprite-equipment";
import { ISpriteEquipmentBulkRouteSignatures } from "#/commands/sprite-equipment-bulk";
import { ISystemCommandSignatures } from "#/commands/system";
import { ITexturesCommandSignatures } from "#/commands/textures";
import { ITexturesBulkRouteSignatures } from "#/commands/textures-bulk";
import { ITranslationsCommandSignatures } from "#/commands/translations";
import { ITransportCommandSignatures } from "#/commands/transport";
import { IVisualsCommandSignatures } from "#/commands/visuals";
import { IVisualsBulkRouteSignatures } from "#/commands/visuals-bulk";
import { IXrayGamedataCommandSignatures } from "#/commands/xray-gamedata";
import { IXraySpawnCommandSignatures } from "#/commands/xray-spawn";

/** Every command any plugin answers, raw ones included, keyed by its wire name. */
export interface IIpcCommandSignatures
  extends
    IArchivesCommandSignatures,
    IAssetsCommandSignatures,
    IAudioCommandSignatures,
    IConfigsCommandSignatures,
    IDialogsCommandSignatures,
    IExternsCommandSignatures,
    IItemsCommandSignatures,
    IJobsCommandSignatures,
    ILevelsCommandSignatures,
    IRenderCommandSignatures,
    ISessionsCommandSignatures,
    ISpriteEquipmentCommandSignatures,
    ISystemCommandSignatures,
    ITexturesCommandSignatures,
    ITranslationsCommandSignatures,
    ITransportCommandSignatures,
    IVisualsCommandSignatures,
    IXrayGamedataCommandSignatures,
    IXraySpawnCommandSignatures {}

/** Every bulk route any plugin serves, keyed by its route. */
export interface IIpcBulkRouteSignatures
  extends
    IArchivesBulkRouteSignatures,
    IAssetsBulkRouteSignatures,
    IItemsBulkRouteSignatures,
    ILevelsBulkRouteSignatures,
    ISpriteEquipmentBulkRouteSignatures,
    ITexturesBulkRouteSignatures,
    IVisualsBulkRouteSignatures {}
