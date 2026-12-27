import { formatNumber } from "@xrf/format";
import { ERenderBloomMode, RenderBloomMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  toRenderSettings,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { TRenderMipChainBloomSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Options of the bloom mode.
 */
export const RENDER_BLOOM_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderBloomMode>> = [
  { label: "Separable blur", value: ERenderBloomMode.SEPARABLE },
  { label: "Mip chain", value: ERenderBloomMode.MIP_CHAIN },
];

/**
 * Formats a strength of the mip-chain bloom.
 */
export function formatBloomStrength(strength: number): string {
  return formatNumber(strength, 1);
}

/**
 * Creates the slider of a mip-chain bloom value, inert while the game's bloom is drawn.
 */
function toMipChainBloomSlider(
  label: string,
  limits: IRenderLimits
): IRenderSliderSetting<TRenderMipChainBloomSettings> {
  return {
    control: ERenderSettingControl.SLIDER,
    format: formatBloomStrength,
    isInert: (bloom: TRenderMipChainBloomSettings) => bloom.mode === ERenderBloomMode.SEPARABLE,
    label,
    limits,
  };
}

/**
 * Control declarations of the mip-chain bloom settings.
 */
export const RENDER_ENHANCED_BLOOM_SETTINGS: TRenderSettings<TRenderMipChainBloomSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.mipChainBloom,
  {
    blur: toMipChainBloomSlider("Blur", toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.blur, 0.1)),
    exposure: toMipChainBloomSlider("Brightness", toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.exposure, 0.5)),
    mode: {
      control: ERenderSettingControl.CHOICE,
      label: "Mode",
      options: RENDER_BLOOM_MODE_OPTIONS,
    },
    sky: toMipChainBloomSlider("Sky", toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.sky, 0.1)),
    threshold: toMipChainBloomSlider("Threshold", toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.threshold, 0.1)),
    vibrance: toMipChainBloomSlider("Vibrance", toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.vibrance, 0.1)),
  }
);
