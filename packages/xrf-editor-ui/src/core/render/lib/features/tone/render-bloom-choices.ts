import { formatNumber } from "@xrf/format";
import { ERenderBloomMode, RenderBloomMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { TRenderMipChainBloomSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_BLOOM_MODE_DESCRIPTIONS: Readonly<Record<RenderBloomMode, string>> = {
  [ERenderBloomMode.SEPARABLE]: "Draws the game's bloom, as the look's bloom settings set it.",
  [ERenderBloomMode.MIP_CHAIN]:
    "Blurs the frame's bright parts and self-lit surfaces wide and screens them over it, in place of the game's bloom.",
};

/**
 * @param mode - A bloom mode.
 * @returns What it does, in a sentence.
 */
export function explainRenderBloomMode(mode: RenderBloomMode): string {
  return RENDER_BLOOM_MODE_DESCRIPTIONS[mode];
}

/** The bloom modes, in the order they are offered. */
export const RENDER_BLOOM_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderBloomMode>> = [
  { label: "Separable blur", value: ERenderBloomMode.SEPARABLE },
  { label: "Mip chain", value: ERenderBloomMode.MIP_CHAIN },
];

/** @returns One of the mip-chain bloom's strengths. */
export function formatBloomStrength(strength: number): string {
  return formatNumber(strength, 1);
}

/**
 * @param label - What it is called.
 * @param description - What it does.
 * @param limits - Between what it is offered.
 * @returns One of the mip-chain bloom's strengths, which tune nothing of the game's bloom.
 */
function toMipChainBloomSlider(
  label: string,
  description: string,
  limits: IRenderLimits
): IRenderSliderSetting<TRenderMipChainBloomSettings> {
  return {
    control: ERenderSettingControl.SLIDER,
    description,
    format: formatBloomStrength,
    isInert: (bloom: TRenderMipChainBloomSettings) => bloom.mode === ERenderBloomMode.SEPARABLE,
    label,
    limits,
  };
}

/** How each mip-chain bloom setting is set, in the settings and the Look popover alike. */
export const RENDER_ENHANCED_BLOOM_SETTINGS: TRenderSettings<TRenderMipChainBloomSettings> = {
  blur: toMipChainBloomSlider(
    "Blur",
    "How wide the glow spreads.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.blur, 0.1)
  ),
  exposure: toMipChainBloomSlider(
    "Brightness",
    "How bright the glow is.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.exposure, 0.5)
  ),
  mode: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderBloomMode,
    label: "Mode",
    options: RENDER_BLOOM_MODE_OPTIONS,
  },
  sky: toMipChainBloomSlider(
    "Sky",
    "How much the sky glows against the rest of the frame.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.sky, 0.1)
  ),
  threshold: toMipChainBloomSlider(
    "Threshold",
    "How bright a part must be to glow: the higher, the less glows.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.threshold, 0.1)
  ),
  vibrance: toMipChainBloomSlider(
    "Vibrance",
    "How saturated the glow is: 1 as the frame's colour, 0 grey.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.mipChainBloom.vibrance, 0.1)
  ),
};
