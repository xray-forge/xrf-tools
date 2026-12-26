import { RENDER_FEATURE_SCHEMA as RENDER_CONTRACT_FEATURE_SCHEMA } from "@xrf/ipc/types/xrf-renderer-contract";

import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { TRenderSettingSchema } from "@/core/render/lib/settings/schema/render-setting-schema";

/**
 * Schema of every feature setting, with the type and bounds the renderer's contract gives it (`SettingSchema`).
 */
export const RENDER_FEATURE_SCHEMA: TRenderSettingSchema<IRenderFeatureSettings> =
  RENDER_CONTRACT_FEATURE_SCHEMA as unknown as TRenderSettingSchema<IRenderFeatureSettings>;
