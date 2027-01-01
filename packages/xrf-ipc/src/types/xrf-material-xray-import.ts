// Auto-generated rust bindings. Do not edit it manually.

import { XrayAsset, XrayResolution } from "#/types/xrf-vfs";

/**
 * Bump shader family a declaration selects: `STextureParams::ETBumpMode` without its two values for no bump
 * (`ETextureParams.h`).
 */
export enum EXrayBumpMode {
  USE = "use",
  PARALLAX = "parallax",
}

/** Every `EXrayBumpMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayBumpMode = `${EXrayBumpMode}`;

/**
 * Result of binding a material's bump pair, following `Texture.cpp`.
 *
 * The variants are ordered from best to worst, and a pair has the worse outcome of its two inputs: a real bump with a
 * dummy companion is `Dummy`.
 */
export enum EXrayBumpOutcome {
  /** No usable declaration: the flat shader variant is used and no bump texture is bound. */
  FLAT = "flat",
  /** Both textures the declaration names were found. */
  BUMPED = "bumped",
  /**
   * At least one input is the engine's flat dummy, because a file whose name contains `_bump` is missing.
   *
   * The surface looks flat but still pays for the bump shader, and the engine logs `! Fallback to default bump map`.
   */
  DUMMY = "dummy",
  /**
   * At least one input is missing and its name lacks `_bump`, so it has no dummy: `ed\ed_not_existing_texture` is
   * bound, or nothing when that is missing too.
   */
  MISSING = "missing",
}

/** Every `EXrayBumpOutcome` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayBumpOutcome = `${EXrayBumpOutcome}`;

/** Use of a detail texture, from the two texture param flags (`TextureDescrManager.cpp`). */
export enum EXrayDetailUsage {
  DIFFUSE = "diffuse",
  BUMP = "bump",
  DIFFUSE_AND_BUMP = "diffuseAndBump",
}

/** Every `EXrayDetailUsage` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayDetailUsage = `${EXrayDetailUsage}`;

/**
 * Bump declaration the engine uses, with both textures it binds.
 *
 * The companion is a separate file, found by appending `#` to the name (`uber_deffer.cpp`), so it can be missing while
 * the bump exists.
 */
export type XrayMaterialBump = {
  mode: XrayBumpMode;
  /**
   * Authoring value that the renderer never reads: only `ETextureParams.cpp` uses `bump_virtual_height`, and parallax
   * depth is the `r2_parallax_h` console variable.
   */
  virtualHeight: number | null;
  /** `normal.gloss`, the texture the declaration names. */
  bump: XrayMaterialBumpInput;
  /** `normal_error.height`, the declared name with `#` appended. */
  companion: XrayMaterialBumpInput;
};

/** One texture of a bump pair, with its resolution. */
export type XrayMaterialBumpInput = {
  /** Engine path the renderer asks for. */
  reference: string;
  resolution: XrayResolution;
};

/** Every `kind` the `XrayMaterialDeclaration` union is told apart by, so a switch or a comparison names one. */
export enum EXrayMaterialDeclaration {
  /** No searched root has a `.thm` for the texture. */
  NO_DESCRIPTOR = "noDescriptor",
  /** A `.thm` was found but could not be parsed. */
  UNREADABLE = "unreadable",
  /**
   * The texture type is one `LoadTHM` skips whole (`TextureDescrManager.cpp`), so its bump chunk is never read.
   *
   * `declared_bump` is the name in that chunk when it declares a usable bump.
   */
  TYPE_DISQUALIFIED = "typeDisqualified",
  /** The descriptor has no bump chunk. */
  NO_BUMP_CHUNK = "noBumpChunk",
  /** The bump mode is `none`, or the reserved value the engine clamps to it (`ETextureParams.cpp:77`). */
  DISABLED = "disabled",
  /** The mode asks for a bump but the name is empty, so `bump_exist()` is false and the flat shader is used. */
  EMPTY_NAME = "emptyName",
  /** The descriptor names a bump, which the renderer tries to bind. */
  DECLARED = "declared",
}

/**
 * Bump declaration of a texture's descriptor, as the engine reads it.
 *
 * Every variant except [`Self::Declared`] renders flat. They are kept apart because each has a different fix.
 */
export type XrayMaterialDeclaration =
  /** No searched root has a `.thm` for the texture. */
  | { kind: "noDescriptor" }
  /** A `.thm` was found but could not be parsed. */
  | { kind: "unreadable"; reason: string }
  /**
   * The texture type is one `LoadTHM` skips whole (`TextureDescrManager.cpp`), so its bump chunk is never read.
   *
   * `declared_bump` is the name in that chunk when it declares a usable bump.
   */
  | { kind: "typeDisqualified"; textureType: number; label: string; declaredBump: string | null }
  /** The descriptor has no bump chunk. */
  | { kind: "noBumpChunk" }
  /** The bump mode is `none`, or the reserved value the engine clamps to it (`ETextureParams.cpp:77`). */
  | { kind: "disabled"; mode: number }
  /** The mode asks for a bump but the name is empty, so `bump_exist()` is false and the flat shader is used. */
  | { kind: "emptyName"; mode: XrayBumpMode }
  /** The descriptor names a bump, which the renderer tries to bind. */
  | { kind: "declared"; mode: XrayBumpMode; name: string };

/** Resolved material the renderer builds for one texture. */
export type XrayMaterialDescriptor = {
  /** Descriptor file the declaration was read from, a level's own before the shared one; `None` when no root has one. */
  descriptor: XrayAsset | null;
  declaration: XrayMaterialDeclaration;
  /** Bound pair, present exactly when the declaration is [`XrayMaterialDeclaration::Declared`]. */
  bump: XrayMaterialBump | null;
  outcome: XrayBumpOutcome;
  /**
   * Detail texture the descriptor names, when the engine reads the descriptor; a level's descriptor without a live one
   * keeps the live one of the shared descriptor.
   */
  detail: XrayMaterialDetail | null;
  /**
   * Lighting model of the texture's surfaces, `m_material`: the class plus its weight, or [`Self::DEFAULT_MATERIAL`]
   * when no descriptor is read or its weight is no number (`TextureDescrManager.cpp`).
   */
  material: number | null;
};

/** Detail texture a descriptor names, and its use by the engine. */
export type XrayMaterialDetail = {
  /** Engine path of the detail texture, without extension, as stored in the chunk. */
  name: string;
  scale: number | null;
  /**
   * Use of the detail, or `None` when neither detail flag is set and the engine ignores the name
   * (`TextureDescrManager.cpp`).
   */
  usage: XrayDetailUsage | null;
};

/** Every `kind` the `XraySurfaceDeclaration` union is told apart by, so a switch or a comparison names one. */
export enum EXraySurfaceDeclaration {
  /** The surface names no shader. */
  UNDECLARED = "undeclared",
  /** No searched root has a `shaders.xr`. */
  NO_LIBRARY = "noLibrary",
  /** The library was found but could not be parsed. */
  UNREADABLE = "unreadable",
  /** The library has no blender of that name. */
  UNDEFINED = "undefined",
  /** No rule describes the blender's class, such as a screen-space effect or one added by a mod's renderer. */
  UNMODELLED = "unmodelled",
  /**
   * A renderer script, which the engine uses instead of the library when one exists (`CResourceManager::Create` calls
   * `_lua_HasShader` first).
   */
  SCRIPTED = "scripted",
  /** A blender, whose class decides the draw mode from these properties. */
  DESCRIBED = "described",
}

/** Shader that a surface's name resolves to, as the renderer reads it. */
export type XraySurfaceDeclaration =
  /** The surface names no shader. */
  | { kind: "undeclared" }
  /** No searched root has a `shaders.xr`. */
  | { kind: "noLibrary" }
  /** The library was found but could not be parsed. */
  | { kind: "unreadable"; reason: string }
  /** The library has no blender of that name. */
  | { kind: "undefined" }
  /** No rule describes the blender's class, such as a screen-space effect or one added by a mod's renderer. */
  | { kind: "unmodelled"; class: string }
  /**
   * A renderer script, which the engine uses instead of the library when one exists (`CResourceManager::Create` calls
   * `_lua_HasShader` first).
   */
  | {
      kind: "scripted";
      /** Logical path of the script. */
      script: string;
      /** Script function of the pass described here, the one the engine compiles as the base element. */
      function: string;
      /** Vertex program of that pass, such as `water_soft`. */
      program: string;
      /** Whether the pass blends. */
      isBlended: boolean;
      /** Whether the pass asks for an alpha test, which on DX10 and DX11 happens only when the pixel shader calls `clip`. */
      isAlphaTested: boolean;
      /** Whether the pass writes depth, which a wall mark does not. */
      isDepthWritten: boolean;
      /** Whether the pass is a wall mark, which the engine draws with its own depth bias. */
      isWallmark: boolean;
    }
  /** A blender, whose class decides the draw mode from these properties. */
  | {
      kind: "described";
      /** Class tag as spelled in `Blender_CLSID.h`, such as `MODEL`, `MODELEbB` or `LM_AREF`. */
      class: string;
      /** Alpha switch of the class, or `None` for a class without one, drawn by its blending token or always opaque. */
      isAlphaUsed: boolean | null;
      /** Authored `Alpha ref`, or the class's default when the file omits it; `None` for a class that writes none. */
      alphaReference: number | null;
      /** `Strict sorting`, written by every class, which takes a model surface out of the deferred path. */
      isStrictSorting: boolean;
    };

/** Drawing of one surface, resolved from its shader name and textures. */
export type XraySurfaceDescriptor = {
  /** Shader the surface names, spelled as in its level or mesh; `None` when it names none. */
  shader: string | null;
  /** Textures the surface names, in order: the base first, then those its class binds. */
  textures: Array<string>;
  /**
   * File the declaration was read from: the renderer script or `shaders.xr`; `None` when the surface names no shader
   * or no library was found.
   */
  library: XrayAsset | null;
  declaration: XraySurfaceDeclaration;
  /**
   * Draw mode. A surface whose shader could not be resolved is opaque, as the DX11 renderer draws it with
   * `stub_default.s`.
   */
  draw: XraySurfaceDraw;
  /**
   * Detail texture that modulates the diffuse colour.
   *
   * `None` for a scripted surface, a class the engine never details, a base texture whose descriptor names none, a
   * terrain blender that names `$null`, and a blended surface, whose forward pass samples only the base.
   */
  detail: XraySurfaceDetail | null;
  /** Four details and mask of a terrain class, `None` for any other class. */
  terrain: XraySurfaceTerrain | null;
  /** Textures a script binds by sampler, over its base and `l_special` passes; empty for a surface drawn by a blender. */
  samplers: Array<XraySurfaceSampler>;
  /** Bump pair of the base texture's descriptor, for a class that binds one in a deferred pass. */
  bump: XrayMaterialBump | null;
  /** Lighting model of the base texture's descriptor, `m_material`; the default for a scripted surface. */
  material: number | null;
  /**
   * Cube that an environment-mapped class mixes in where the base's alpha is low, `oT2_Name`; `None` for a class
   * without one.
   */
  environment: string | null;
  /** Whether the base texture is sampled clamped rather than wrapped, `Texture clamp`. */
  isTextureClamped: boolean;
  /** Whether the surface also draws into the distortion target, by an `l_special` pass with `distort(true)`. */
  isDistorting: boolean;
  /**
   * Light of a self-lit surface, whose script has `emissive(true)` in the base pass and an `l_special` pass; `None`
   * for any other.
   */
  emission: XraySurfaceEmission | null;
  /** Fade of a surface whose script draws it unlit by its angle to the eye (`models\xdistort*`); `None` for any other. */
  fade: XraySurfaceFade | null;
  /**
   * Whether the surface casts no shadow: its script has no `l_point`, from which the deferred renderers compile the
   * shadow element.
   */
  isShadowless: boolean;
  /**
   * Whether this is an object the level stores as a tree, `Object LOD` of `B_TREE`, drawn by `tree_s` and not moved by
   * wind.
   */
  isObjectLod: boolean;
};

/** Detail texture that modulates a surface's diffuse colour. */
export type XraySurfaceDetail = {
  /** Engine path of the detail texture, without extension. */
  reference: string;
  /** Number of repeats across the surface's base coordinate, `dt_params.xyz` (`TextureDescrManager.cpp`). */
  scale: number | null;
  /**
   * Bump pair of the detail texture, added to the surface's (`uber_deffer.cpp`, `_db`); `None` unless the detail's
   * usage includes bump and the surface has a pair of its own.
   */
  bump: XrayMaterialBump | null;
};

/** Every `kind` the `XraySurfaceDraw` union is told apart by, so a switch or a comparison names one. */
export enum EXraySurfaceDraw {
  /** Every texel is drawn, and the texture's alpha is ignored. */
  OPAQUE = "opaque",
  /** Texels below the reference are discarded and the rest are drawn opaque, in the g-buffer pass. */
  ALPHA_TESTED = "alphaTested",
  /** Drawn in a forward pass, source alpha over inverse source alpha, with an alpha test against the reference. */
  BLENDED = "blended",
  /**
   * Added to the destination, as a glow is. `is_weighted` multiplies the source by its alpha (`ALPHA-ADD`,
   * `blend(srcalpha, one)`) instead of adding it whole (`ADD`, `blend(one, one)`).
   */
  ADDED = "added",
  /**
   * Multiplied into the destination, as a decal that darkens a wall is. `is_doubled` is `MUL_2X`, whose destination
   * factor is the source colour instead of zero.
   */
  MULTIPLIED = "multiplied",
  /** Blended by an equation that keeps the destination and drops the source, so nothing is drawn. */
  INVISIBLE = "invisible",
  /**
   * Drawn by a `water` program: reflects the sky, ripples and distorts what is behind it.
   *
   * `is_soft` marks a program that blends by the depth behind it, as `water_soft` of the vanilla engine and every
   * water program of the extended engine do; plain `water` does not blend.
   */
  WATER = "water",
}

/** Draw mode of a surface once its shader is compiled. */
export type XraySurfaceDraw =
  /** Every texel is drawn, and the texture's alpha is ignored. */
  | { kind: "opaque" }
  /** Texels below the reference are discarded and the rest are drawn opaque, in the g-buffer pass. */
  | { kind: "alphaTested"; reference: number }
  /** Drawn in a forward pass, source alpha over inverse source alpha, with an alpha test against the reference. */
  | { kind: "blended"; reference: number }
  /**
   * Added to the destination, as a glow is. `is_weighted` multiplies the source by its alpha (`ALPHA-ADD`,
   * `blend(srcalpha, one)`) instead of adding it whole (`ADD`, `blend(one, one)`).
   */
  | { kind: "added"; reference: number; isWeighted: boolean }
  /**
   * Multiplied into the destination, as a decal that darkens a wall is. `is_doubled` is `MUL_2X`, whose destination
   * factor is the source colour instead of zero.
   */
  | { kind: "multiplied"; isDoubled: boolean }
  /** Blended by an equation that keeps the destination and drops the source, so nothing is drawn. */
  | { kind: "invisible" }
  /**
   * Drawn by a `water` program: reflects the sky, ripples and distorts what is behind it.
   *
   * `is_soft` marks a program that blends by the depth behind it, as `water_soft` of the vanilla engine and every
   * water program of the extended engine do; plain `water` does not blend.
   */
  | { kind: "water"; isSoft: boolean };

/**
 * Light that a self-lit surface writes into the light buffer, before the lights are added.
 *
 * Its script has `emissive(true)` in the base pass and one of the engine's emissive programs in `l_special`.
 */
export enum EXraySurfaceEmission {
  /**
   * `accum_emissive.ps` of `models\selflight`: 16 in every channel, specular included, which washes out all but pure
   * colours to white.
   */
  BRIGHT = "bright",
  /** `accum_emissivel.ps` of `models\selflightl`: 1 in colour and 0 in specular, which shows the albedo unchanged. */
  DIM = "dim",
}

/** Every `EXraySurfaceEmission` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XraySurfaceEmission = `${EXraySurfaceEmission}`;

/**
 * Unlit drawing of a model that fades by its angle to the eye.
 *
 * The script's base pass colours each vertex by the fade (`model_distort` or `model_distort_inv`) and uses a particle
 * pixel program.
 */
export type XraySurfaceFade = {
  /**
   * Whether the surface is strongest where it faces the eye, `|dot(view, normal)|` (`model_distort_inv`), instead of
   * at its rim, `1 - |dot(view, normal)|` (`model_distort`).
   */
  isFacing: boolean;
  /**
   * Whether every channel is the faded alpha (`particle_alphaonly`), instead of the texel times the fade (`particle`,
   * `particle_hard`).
   */
  isAlphaOnly: boolean;
};

/** Texture a surface's script binds to a sampler. */
export type XraySurfaceSampler = {
  /** Script function whose pass binds it: `normal` for the surface itself, `l_special` for its distortion. */
  element: string;
  /** Name of the sampler in the shader, such as `s_nmap`. */
  name: string;
  /** Engine path of the texture, without extension. */
  texture: string;
};

/**
 * Terrain layers of `B_BmmD` under the deferred renderers (`Blender_BmmD_deferred.cpp`): four details with bumps,
 * weighted by the four channels of a mask.
 */
export type XraySurfaceTerrain = {
  /** Mask texture: the base texture's reference with `_mask` appended. */
  mask: string;
  /** Details weighted by the mask's red, green, blue and alpha, `R2-R` to `R2-A`. */
  layers: [XraySurfaceTerrainLayer, XraySurfaceTerrainLayer, XraySurfaceTerrainLayer, XraySurfaceTerrainLayer];
};

/** One of a terrain's four details, with its bump. */
export type XraySurfaceTerrainLayer = {
  /** Engine path of the detail texture, without extension. */
  reference: string;
  /** Bump of the detail: its reference with `_bump` appended. */
  bump: string;
};
