import {
  ERenderAntialiasing,
  ERenderDebugView,
  ERenderSurfaceColor,
  RenderAntialiasing,
  RenderDebugView,
  RenderSurfaceColor,
} from "@xrf/ipc/types/xrf-renderer-contract";

/**
 * What the level viewport shows of its surfaces: the finished frame, the frame with every surface clay or tinted by
 * its shader, or one of the targets the frame is built from.
 */
export enum ELevelShading {
  FINAL = "final",
  CLAY = "clay",
  SHADER = "shader",
  ALBEDO = "albedo",
  GLOSS = "gloss",
  NORMAL = "normal",
  NORMAL_MAPS = "normalMaps",
  PARALLAX = "parallax",
  HEIGHT_MAPS = "heightMaps",
  SAMPLED_MIP = "sampledMip",
  ALBEDO_RANGE = "albedoRange",
  OVERDRAW = "overdraw",
  QUAD_OVERDRAW = "quadOverdraw",
  CASCADES = "cascades",
  LIGHTS_PER_CLUSTER = "lightsPerCluster",
  LUMINANCE = "luminance",
  HEMI = "hemi",
  SUN = "sun",
  DETAIL_SUN = "detailSun",
  DETAIL_HEMI = "detailHemi",
  DETAIL_LIGHT = "detailLight",
  AI_HIGH_COVER = "aiHighCover",
  AI_LOW_COVER = "aiLowCover",
  AI_LINKS = "aiLinks",
  MATERIAL = "material",
  G_BUFFER_FLAGS = "gBufferFlags",
  DEPTH = "depth",
  LIGHT = "light",
  SPECULAR = "specular",
  AMBIENT_OCCLUSION = "ambientOcclusion",
  INDIRECT_LIGHT = "indirectLight",
  REFLECTIONS = "reflections",
  REFLECTION_ENDS = "reflectionEnds",
  MOTION_VECTORS = "motionVectors",
  FSR_MASKS = "fsrMasks",
  FSR_HISTORY_TRUST = "fsrHistoryTrust",
  FSR_LOCKS = "fsrLocks",
  FSR_LUMA_INSTABILITY = "fsrLumaInstability",
  FSR_FRAME_SHARE = "fsrFrameShare",
}

/** One shading as it is offered to choose. */
export interface ILevelShadingChoice {
  value: ELevelShading;
  label: string;
  /** The heading it is listed under: `Frame` for the frame's own looks, the others for the targets it is built from. */
  section: "Frame" | "Surfaces" | "Light" | "AI map" | "Temporal";
  /** One line on what it shows and how to read its colours. */
  description: string;
  /** The surfaces' colour it draws with. */
  surfaceColor: RenderSurfaceColor;
  /** The picture it shows. */
  debugView: RenderDebugView;
}

/** FSR's own targets, offered only while FSR resolves the frame. */
const FSR_SHADINGS: ReadonlySet<ELevelShading> = new Set([
  ELevelShading.FSR_MASKS,
  ELevelShading.FSR_HISTORY_TRUST,
  ELevelShading.FSR_LOCKS,
  ELevelShading.FSR_LUMA_INSTABILITY,
  ELevelShading.FSR_FRAME_SHARE,
]);

/**
 * Every shading, in the order offered: the frame's three looks and its two overdraws, the surfaces' targets, the
 * light's, the AI map's nodes, then what the frame carries over from the last one.
 */
export const LEVEL_SHADINGS: ReadonlyArray<ILevelShadingChoice> = (
  [
    {
      section: "Frame",
      label: "Final frame",
      description: "The finished frame, every pass applied.",
      value: ELevelShading.FINAL,
      debugView: ERenderDebugView.FINAL,
    },
    {
      section: "Frame",
      label: "Clay",
      description: "One grey for every surface, so the shapes and the light read alone.",
      value: ELevelShading.CLAY,
      debugView: ERenderDebugView.FINAL,
    },
    {
      section: "Frame",
      label: "Shader colours",
      description: "Each surface tinted by its shader, so neighbouring surfaces tell apart.",
      value: ELevelShading.SHADER,
      debugView: ERenderDebugView.FINAL,
    },
    {
      section: "Frame",
      label: "Overdraw",
      description: "How many surfaces were drawn over each pixel, hidden or not: blue one, to red at eight.",
      value: ELevelShading.OVERDRAW,
      debugView: ERenderDebugView.OVERDRAW,
    },
    {
      section: "Frame",
      label: "Quad overdraw",
      description: "How many times each 2 by 2 pixel quad is shaded, once a triangle seen in it: blue once, red four.",
      value: ELevelShading.QUAD_OVERDRAW,
      debugView: ERenderDebugView.QUAD_OVERDRAW,
    },
    {
      section: "Surfaces",
      label: "Albedo",
      description: "Each surface's own colour, before any light.",
      value: ELevelShading.ALBEDO,
      debugView: ERenderDebugView.ALBEDO,
    },
    {
      section: "Surfaces",
      label: "Albedo range",
      description: "Each surface's colour as linear albedo: grey within 3% to 90%, blue darker, red brighter.",
      value: ELevelShading.ALBEDO_RANGE,
      debugView: ERenderDebugView.ALBEDO_RANGE,
    },
    {
      section: "Surfaces",
      label: "Gloss",
      description: "How glossy each surface is, from black for matte to white.",
      value: ELevelShading.GLOSS,
      debugView: ERenderDebugView.GLOSS,
    },
    {
      section: "Surfaces",
      label: "Normal",
      description: "The way each surface faces, relative to the camera, as colour.",
      value: ELevelShading.NORMAL,
      debugView: ERenderDebugView.NORMAL,
    },
    {
      section: "Surfaces",
      label: "Normal maps",
      description:
        "Each normal-mapped surface's normal as colour, lavender where flat; red where a surface has no normal map.",
      value: ELevelShading.NORMAL_MAPS,
      debugView: ERenderDebugView.NORMAL_MAPS,
    },
    {
      section: "Surfaces",
      label: "Parallax",
      description: "How far parallax shifts each texture, across in red and down in green; grey where none is taken.",
      value: ELevelShading.PARALLAX,
      debugView: ERenderDebugView.PARALLAX,
    },
    {
      section: "Surfaces",
      label: "Height maps",
      description: "The height maps parallax reads, from black low to white high; dim blue where a surface has none.",
      value: ELevelShading.HEIGHT_MAPS,
      debugView: ERenderDebugView.HEIGHT_MAPS,
    },
    {
      section: "Surfaces",
      label: "Sampled mip",
      description:
        "The mip each surface's texture is read at: green its full size, blue magnified, yellow to red smaller.",
      value: ELevelShading.SAMPLED_MIP,
      debugView: ERenderDebugView.SAMPLED_MIP,
    },
    {
      section: "Surfaces",
      label: "Material",
      description: "The lighting model each surface is shaded with, one grey a model.",
      value: ELevelShading.MATERIAL,
      debugView: ERenderDebugView.MATERIAL,
    },
    {
      section: "Surfaces",
      label: "G-buffer flags",
      description:
        "Each surface's kind: grass light green, leaves deep green, self-lit yellow, terrain brown, marched steep blue.",
      value: ELevelShading.G_BUFFER_FLAGS,
      debugView: ERenderDebugView.G_BUFFER_FLAGS,
    },
    {
      section: "Surfaces",
      label: "Depth",
      description: "The distance from the camera, from dark near to light far.",
      value: ELevelShading.DEPTH,
      debugView: ERenderDebugView.DEPTH,
    },
    {
      section: "Light",
      label: "Baked hemisphere",
      description: "How much of the sky each surface sees, as the level compiler baked it.",
      value: ELevelShading.HEMI,
      debugView: ERenderDebugView.HEMI,
    },
    {
      section: "Light",
      label: "Baked sun",
      description: "How much of the sun each surface gets, as the level compiler baked it.",
      value: ELevelShading.SUN,
      debugView: ERenderDebugView.SUN,
    },
    {
      section: "Light",
      label: "Detail slot sun",
      description: "The sun each 2 m grass slot stores, its 16 steps as greys; dim elsewhere.",
      value: ELevelShading.DETAIL_SUN,
      debugView: ERenderDebugView.DETAIL_SUN,
    },
    {
      section: "Light",
      label: "Detail slot hemisphere",
      description: "How much sky each 2 m grass slot stores, its 16 steps as greys; dim elsewhere.",
      value: ELevelShading.DETAIL_HEMI,
      debugView: ERenderDebugView.DETAIL_HEMI,
    },
    {
      section: "Light",
      label: "Detail slot lights",
      description: "The local light each 2 m grass slot stores, as its colour; dim elsewhere.",
      value: ELevelShading.DETAIL_LIGHT,
      debugView: ERenderDebugView.DETAIL_LIGHT,
    },
    {
      section: "Light",
      label: "Accumulated light",
      description: "The light the sun and the lights add up to, before the surfaces' colour.",
      value: ELevelShading.LIGHT,
      debugView: ERenderDebugView.LIGHT,
    },
    {
      section: "Light",
      label: "Accumulated specular",
      description: "The highlights the sun and the lights add up to, kept apart from their diffuse light.",
      value: ELevelShading.SPECULAR,
      debugView: ERenderDebugView.SPECULAR,
    },
    {
      section: "Light",
      label: "Shadow cascades",
      description:
        "The sun shadow map shading each pixel, darker where shadowed; striped where the grass casts shadows.",
      value: ELevelShading.CASCADES,
      debugView: ERenderDebugView.CASCADES,
    },
    {
      section: "Light",
      label: "Lights per cluster",
      description: "How many lights the cluster of each pixel lists: blue one, to red at sixteen.",
      value: ELevelShading.LIGHTS_PER_CLUSTER,
      debugView: ERenderDebugView.LIGHTS_PER_CLUSTER,
    },
    {
      section: "Light",
      label: "Ambient occlusion",
      description: "How much ambient light the screen-space occlusion leaves; white where it is off.",
      value: ELevelShading.AMBIENT_OCCLUSION,
      debugView: ERenderDebugView.AMBIENT_OCCLUSION,
    },
    {
      section: "Light",
      label: "Indirect light",
      description: "The bounced light as it would light a white surface; black where none is gathered.",
      value: ELevelShading.INDIRECT_LIGHT,
      debugView: ERenderDebugView.INDIRECT_LIGHT,
    },
    {
      section: "Light",
      label: "Reflections",
      description: "What each reflection ray met; deep blue where it met nothing, black where none is traced.",
      value: ELevelShading.REFLECTIONS,
      debugView: ERenderDebugView.REFLECTIONS,
    },
    {
      section: "Light",
      label: "Reflection rays",
      description: "How each reflection ray ended, one colour a reason; black where none is traced.",
      value: ELevelShading.REFLECTION_ENDS,
      debugView: ERenderDebugView.REFLECTION_ENDS,
    },
    {
      section: "Light",
      label: "Luminance",
      description: "The scene's brightness in stops from middle grey: grey at it, blue below, green to red above.",
      value: ELevelShading.LUMINANCE,
      debugView: ERenderDebugView.LUMINANCE,
    },
    {
      section: "AI map",
      label: "High cover",
      description: "Each AI node's cover from standing height, its four directions' mean: black covered, white open.",
      value: ELevelShading.AI_HIGH_COVER,
      debugView: ERenderDebugView.AI_HIGH_COVER,
    },
    {
      section: "AI map",
      label: "Low cover",
      description: "Each AI node's cover from crouching height, its four directions' mean: black covered, white open.",
      value: ELevelShading.AI_LOW_COVER,
      debugView: ERenderDebugView.AI_LOW_COVER,
    },
    {
      section: "AI map",
      label: "Missing links",
      description: "How many neighbours each AI node lacks: green none, yellow, orange, red, dark red for all four.",
      value: ELevelShading.AI_LINKS,
      debugView: ERenderDebugView.AI_LINKS,
    },
    {
      section: "Temporal",
      label: "Motion vectors",
      description: "How far each surface moved on the screen since the last frame: red across, green down, grey still.",
      value: ELevelShading.MOTION_VECTORS,
      debugView: ERenderDebugView.MOTION_VECTORS,
    },
    {
      section: "Temporal",
      label: "FSR masks",
      description:
        "FSR's masks: how reactive each pixel is in red, how disoccluded in green, how far its shading changed in blue.",
      value: ELevelShading.FSR_MASKS,
      debugView: ERenderDebugView.FSR_MASKS,
    },
    {
      section: "Temporal",
      label: "FSR history trust",
      description: "How far FSR trusts each pixel's history, from black for none to white; red where it starts afresh.",
      value: ELevelShading.FSR_HISTORY_TRUST,
      debugView: ERenderDebugView.FSR_HISTORY_TRUST,
    },
    {
      section: "Temporal",
      label: "FSR locks",
      description: "FSR's locks on thin features in green; red where a lock was found this frame.",
      value: ELevelShading.FSR_LOCKS,
      debugView: ERenderDebugView.FSR_LOCKS,
    },
    {
      section: "Temporal",
      label: "FSR luma instability",
      description: "How strongly FSR finds each pixel's brightness flickering back to an earlier frame's.",
      value: ELevelShading.FSR_LUMA_INSTABILITY,
      debugView: ERenderDebugView.FSR_LUMA_INSTABILITY,
    },
    {
      section: "Temporal",
      label: "FSR frame share",
      description:
        "How much of each pixel FSR takes from this frame rather than its history, from black for none to white.",
      value: ELevelShading.FSR_FRAME_SHARE,
      debugView: ERenderDebugView.FSR_FRAME_SHARE,
    },
  ] satisfies ReadonlyArray<Omit<ILevelShadingChoice, "surfaceColor">>
).map((choice) => ({ ...choice, surfaceColor: toSurfaceColor(choice.value) }));

/** The same without FSR's own targets, for a frame FSR does not draw. */
const LEVEL_SHADINGS_WITHOUT_FSR: ReadonlyArray<ILevelShadingChoice> = LEVEL_SHADINGS.filter(
  (choice) => !FSR_SHADINGS.has(choice.value)
);

/**
 * @param shading - What the viewport shows.
 * @returns How it is offered: its label, section, description, the surfaces' colour and the picture.
 */
export function getLevelShading(shading: ELevelShading): ILevelShadingChoice {
  return LEVEL_SHADINGS.find((choice) => choice.value === shading) ?? LEVEL_SHADINGS[0];
}

/**
 * @param antialiasing - What smooths the view's frame.
 * @returns The shadings offered with it: FSR's own targets only while FSR resolves the frame.
 */
export function getLevelShadings(antialiasing: RenderAntialiasing): ReadonlyArray<ILevelShadingChoice> {
  return antialiasing === ERenderAntialiasing.FSR ? LEVEL_SHADINGS : LEVEL_SHADINGS_WITHOUT_FSR;
}

/**
 * @param shading - What the view asks to show.
 * @param antialiasing - What smooths the view's frame.
 * @returns What it shows: the final frame in place of one of FSR's targets while FSR does not resolve the frame.
 */
export function toShownLevelShading(shading: ELevelShading, antialiasing: RenderAntialiasing): ELevelShading {
  return FSR_SHADINGS.has(shading) && antialiasing !== ERenderAntialiasing.FSR ? ELevelShading.FINAL : shading;
}

function toSurfaceColor(shading: ELevelShading): RenderSurfaceColor {
  switch (shading) {
    case ELevelShading.CLAY:
      return ERenderSurfaceColor.CLAY;

    case ELevelShading.SHADER:
      return ERenderSurfaceColor.SHADER;

    default:
      return ERenderSurfaceColor.TEXTURED;
  }
}
