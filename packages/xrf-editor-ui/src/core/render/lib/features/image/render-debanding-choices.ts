import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderDebandingSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Control declarations of the sky debanding settings.
 */
export const RENDER_DEBANDING_SETTINGS: TRenderSettings<TRenderDebandingSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.debanding,
  {
    // Drawn by its own toggle, which turns on the smoothed mode and describes the mode in use.
    mode: {
      control: ERenderSettingControl.CUSTOM,
      label: "Debanding",
    },
  }
);
