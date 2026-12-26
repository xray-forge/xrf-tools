import { formatCount, formatNumber } from "@xrf/format";
import {
  ERenderAntialiasing,
  RenderAppliedLighting,
  RenderAppliedReport,
  RenderBloomMode,
  RenderViewOptions,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { describeRenderAntialiasing } from "@/core/render/lib/features/image/render-antialiasing-choices";
import {
  describeRenderScale,
  RENDER_UPSCALING_SETTINGS,
} from "@/core/render/lib/features/image/render-upscaling-choices";
import { describeRenderLightShadowFilter } from "@/core/render/lib/features/lighting/render-lights-choices";
import { formatShadowFilter } from "@/core/render/lib/features/lighting/render-shadow-choices";
import { RENDER_BLOOM_MODE_OPTIONS } from "@/core/render/lib/features/tone/render-bloom-choices";
import {
  describeRenderAmbientOcclusionMethod,
  describeRenderAmbientOcclusionSearch,
} from "@/core/render/lib/features/tracing/render-ambient-occlusion-choices";
import { formatIndirectLightIntensity } from "@/core/render/lib/features/tracing/render-indirect-light-choices";
import { formatReflectionIntensity } from "@/core/render/lib/features/tracing/render-reflection-choices";
import { describeRenderTraceSize } from "@/core/render/lib/features/tracing/render-trace-size-choices";
import { formatFogDensity, formatFogHeight, formatFogShare } from "@/core/render/lib/features/world/render-fog-choices";
import { formatGrassDensity, formatGrassRadius } from "@/core/render/lib/features/world/render-grass-choices";

/**
 * Readout of one value that the renderer applied to a level.
 */
export interface ILevelAppliedReadout {
  label: string;
  /** Whether the value is shown in a monospace font. */
  isMonospace?: boolean;
  /**
   * Reads the applied value, with the requested one when the renderer changed it.
   *
   * @returns The text, or null when the report has nothing for this readout.
   */
  read: (applied: RenderAppliedReport, requested: RenderViewOptions) => Nullable<string>;
}

/**
 * Section of applied readouts in the Renderer panel.
 */
export interface ILevelAppliedSection {
  title: string;
  /** Returns whether the report has values for the section; it is always shown by default. */
  isShown?: (applied: RenderAppliedReport) => boolean;
  readouts: ReadonlyArray<ILevelAppliedReadout>;
}

/**
 * Formats an applied value, with the requested one when they differ.
 *
 * @param value - Applied value as text.
 * @param asked - Requested value in the same format.
 */
export function toLevelAppliedChange(value: string, asked: string): string {
  return value === asked ? value : `${value} · asked ${asked}`;
}

/**
 * Formats three channels.
 */
function formatTriple(values: ReadonlyArray<Nullable<number>>): string {
  return values.map((value: Nullable<number>) => formatNumber(value ?? 0, 2)).join("  ");
}

/**
 * Returns the name of a bloom mode, as in the settings.
 */
function describeBloomMode(mode: RenderBloomMode): string {
  return RENDER_BLOOM_MODE_OPTIONS.find((option) => option.value === mode)?.label ?? mode;
}

/**
 * Formats the widths of the shadow cascades, nearest first.
 */
function formatCascades(cascades: ReadonlyArray<Nullable<number>>): string {
  return `${cascades.map((width: Nullable<number>) => formatNumber(width ?? 0, 0)).join(" / ")} m`;
}

/**
 * Reads a value of the weather's lighting, or null for a report without it.
 */
function readLighting(
  applied: RenderAppliedReport,
  read: (lighting: RenderAppliedLighting) => string
): Nullable<string> {
  return applied.lighting ? read(applied.lighting) : null;
}

/**
 * Sections of what the renderer applied to a level.
 *
 * A readout also shows the requested value (`RenderViewOptions`) when the renderer can draw something else.
 */
export const LEVEL_APPLIED_SECTIONS: ReadonlyArray<ILevelAppliedSection> = [
  {
    readouts: [
      {
        label: "Antialiasing",
        read: (applied, requested) =>
          toLevelAppliedChange(
            describeRenderAntialiasing(applied.antialiasing),
            describeRenderAntialiasing(requested.features.antialiasing)
          ),
      },
      {
        label: RENDER_UPSCALING_SETTINGS.isRayReconstructed.label,
        read: (applied, requested) =>
          applied.antialiasing === ERenderAntialiasing.DLSS
            ? toLevelAppliedChange(
                applied.isRayReconstructed ? "On" : "Off",
                requested.output.upscaling.isRayReconstructed ? "On" : "Off"
              )
            : null,
      },
      {
        label: RENDER_UPSCALING_SETTINGS.scale.label,
        read: (applied, requested) =>
          toLevelAppliedChange(
            describeRenderScale(applied.renderScale),
            describeRenderScale(requested.output.upscaling.scale)
          ),
      },
      {
        label: "Bloom",
        read: (applied, requested) =>
          applied.bloom
            ? toLevelAppliedChange(
                describeBloomMode(applied.bloom),
                describeBloomMode(requested.features.mipChainBloom.mode)
              )
            : "Off",
      },
      {
        label: "Sky debanding",
        read: (applied) => (applied.isSkyDebanded ? "Smoothed" : "The sky as drawn"),
      },
    ],
    title: "Applied image",
  },
  {
    readouts: [
      {
        label: "Ambient occlusion",
        read: (applied) =>
          applied.ambientOcclusion
            ? [
                applied.ambientOcclusionMethod
                  ? describeRenderAmbientOcclusionMethod(applied.ambientOcclusionMethod)
                  : null,
                describeRenderAmbientOcclusionSearch(applied.ambientOcclusion),
              ]
                .filter((it): it is string => it !== null)
                .join(", ")
            : "Off",
      },
      {
        label: "Indirect light",
        read: (applied) =>
          applied.indirectLight
            ? `${formatIndirectLightIntensity(applied.indirectLight.intensity ?? 0)} · ` +
              (applied.indirectLight.isShared ? "in VBAO's search" : "its own search")
            : "Off",
      },
      {
        label: "Reflections",
        read: (applied) =>
          applied.reflections
            ? `${formatReflectionIntensity(applied.reflections.intensity ?? 0)} · ` +
              `${describeRenderTraceSize(applied.reflections.traceSize).toLowerCase()} size · ` +
              `${formatCount(applied.reflections.steps)} steps`
            : "The cube alone",
      },
      {
        label: "Lights",
        read: (applied) =>
          applied.lights
            ? [
                applied.lights.isShadowed
                  ? `shadowed, ${describeRenderLightShadowFilter(applied.lights.shadowFilter).toLowerCase()} filter`
                  : "unshadowed",
                applied.lights.isLevelLights ? "with the level's own" : null,
              ]
                .filter((it): it is string => it !== null)
                .join(", ")
            : "Off",
      },
      {
        label: "Sun shadows",
        read: (applied, requested) => {
          const shadows = applied.shadows;
          const asked = requested.features.shadows;

          return shadows
            ? `${toLevelAppliedChange(formatCascades(shadows.cascades), formatCascades(asked.cascades))} · ` +
                `${toLevelAppliedChange(String(shadows.resolution), String(asked.resolution))} texels · ` +
                toLevelAppliedChange(formatShadowFilter(shadows.filter), formatShadowFilter(asked.filter)).toLowerCase()
            : "Off";
        },
      },
    ],
    title: "Applied lighting",
  },
  {
    readouts: [
      {
        label: "Grass",
        read: ({ grass }) =>
          grass
            ? `${formatGrassRadius(grass.radius ?? 0)} · ${formatGrassDensity(grass.density ?? 0)} · ` +
              (grass.tufts < grass.wanted
                ? `${formatCount(grass.tufts)} of ${formatCount(grass.wanted)} tufts, capped by a GPU buffer limit`
                : `${formatCount(grass.wanted)} tufts`)
            : "Off",
      },
      { label: "Water", read: (applied) => (applied.isWater ? "Drawn" : "Off") },
      {
        label: "Height fog",
        read: ({ heightFog }) =>
          heightFog
            ? `${formatFogHeight(heightFog.height ?? 0)} · ${formatFogDensity(heightFog.density ?? 0)} · ` +
              (heightFog.scattering ? `${formatFogShare(heightFog.scattering)} scattering` : "no scattering") +
              ((heightFog.indoorShare ?? 1) < 1 ? ` · ${formatFogShare(heightFog.indoorShare ?? 1)} indoors` : "")
            : "The engine's fog alone",
      },
    ],
    title: "Applied world",
  },
  {
    isShown: (applied) => applied.lighting !== null,
    readouts: [
      {
        isMonospace: true,
        label: "Sun direction",
        read: (applied) => readLighting(applied, (it) => formatTriple(it.sunDirection)),
      },
      {
        isMonospace: true,
        label: "Sun colour",
        read: (applied) => readLighting(applied, (it) => formatTriple(it.sunColor)),
      },
      {
        isMonospace: true,
        label: "Ambient",
        read: (applied) => readLighting(applied, (it) => formatTriple(it.ambient)),
      },
      {
        isMonospace: true,
        label: "Hemisphere",
        read: (applied) => readLighting(applied, (it) => formatTriple(it.hemisphere)),
      },
      {
        label: "Fog",
        read: (applied) =>
          readLighting(applied, (it) =>
            it.fog
              ? `${formatNumber(it.fog.distance ?? 0, 0)} m · density ${formatNumber(it.fog.density ?? 0, 2)}`
              : "None"
          ),
      },
      { label: "Rain", read: (applied) => readLighting(applied, (it) => formatNumber(it.rainDensity ?? 0, 2)) },
      { label: "Tree sway", read: (applied) => readLighting(applied, (it) => formatNumber(it.treeSway ?? 0, 3)) },
      {
        label: "Water intensity",
        read: (applied) => readLighting(applied, (it) => formatNumber(it.waterIntensity ?? 0, 2)),
      },
    ],
    title: "Applied weather",
  },
];
