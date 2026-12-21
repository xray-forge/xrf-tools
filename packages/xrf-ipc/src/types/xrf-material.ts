// Auto-generated rust bindings. Do not edit it manually.

import { XrayAsset, XrayResolution } from "#/types/xrf-vfs";

/**
 * Which bump shader family a declaration selects, `STextureParams::ETBumpMode` without the two values that mean no
 * bump at all (`ETextureParams.h`).
 */
export enum EXrayBumpMode {
  USE = "use",
  PARALLAX = "parallax",
}

/** Every `EXrayBumpMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayBumpMode = `${EXrayBumpMode}`;

/**
 * What the renderer ends up drawing for a material, mirroring `Texture.cpp`.
 *
 * Ordered from best to worst so the outcome of a pair is the worse of its two inputs: a real bump over a dummy
 * companion is `Dummy`, and a dummy bump beside a companion that fell to the not-existing texture is `Missing`.
 */
export enum EXrayBumpOutcome {
  /** No usable declaration, so the flat shader variant is selected and no bump input is bound. */
  FLAT = "flat",
  /** Both inputs resolved to the files the declaration names. */
  BUMPED = "bumped",
  /**
   * The bump shader variant is selected and at least one input is the engine's flat dummy, because the declared name
   * contains `_bump` and its file is absent. The surface renders flat while paying the bump path, and the engine logs
   * `! Fallback to default bump map`.
   */
  DUMMY = "dummy",
  /**
   * At least one input is absent and has no dummy: its name lacks `_bump`, so `ed\ed_not_existing_texture` is bound
   * in its place, or nothing at all when even that is missing.
   */
  MISSING = "missing",
}

/** Every `EXrayBumpOutcome` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayBumpOutcome = `${EXrayBumpOutcome}`;

/** How a detail texture is applied, from the two texture param flags (`TextureDescrManager.cpp`). */
export enum EXrayDetailUsage {
  DIFFUSE = "diffuse",
  BUMP = "bump",
  DIFFUSE_AND_BUMP = "diffuseAndBump",
}

/** Every `EXrayDetailUsage` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayDetailUsage = `${EXrayDetailUsage}`;

/**
 * A live bump declaration and both inputs it binds.
 *
 * Two inputs rather than one, because the companion is a separate file the engine derives by appending `#`
 * (`uber_deffer.cpp`) and it can be absent while the bump exists; that is the case the pair exists to show.
 */
export type XrayMaterialBump = {
  mode: XrayBumpMode;
  /**
   * Authoring data only. The renderer never reads it: parallax depth is the `r2_parallax_h` console variable, and
   * `bump_virtual_height` appears in `ETextureParams.cpp` load, save and the editor grid and nowhere else.
   */
  virtualHeight: number | null;
  /** `normal.gloss`, the texture the declaration names. */
  bump: XrayMaterialBumpInput;
  /** `normal_error.height`, the declared name with `#` appended. */
  companion: XrayMaterialBumpInput;
};

/** One of the two textures a bump declaration makes the renderer bind, and what binding it came to. */
export type XrayMaterialBumpInput = {
  /** The engine path the renderer asks for, verbatim. */
  reference: string;
  resolution: XrayResolution;
};

/** Every `kind` the `XrayMaterialDeclaration` union is told apart by, so a switch or a comparison names one. */
export enum EXrayMaterialDeclaration {
  /** No `.thm` sits beside the texture in any searched root. */
  NO_DESCRIPTOR = "noDescriptor",
  /** A `.thm` was located and could not be read as one. */
  UNREADABLE = "unreadable",
  /**
   * The descriptor's texture type is one `LoadTHM` skips whole (`TextureDescrManager.cpp`), so whatever its bump
   * chunk declares is never read. `declared_bump` is that chunk's used name, when it has one, so the panel can say
   * the declaration is fine and the type is not.
   */
  TYPE_DISQUALIFIED = "typeDisqualified",
  /** The descriptor carries no bump chunk at all. */
  NO_BUMP_CHUNK = "noBumpChunk",
  /** The bump chunk's mode is `none`, or the reserved value the engine clamps to it (`ETextureParams.cpp:77`). */
  DISABLED = "disabled",
  /** The mode asks for a bump and the name is empty, so `bump_exist()` is false and the flat shader is selected. */
  EMPTY_NAME = "emptyName",
  /** A bump the renderer will try to bind. */
  DECLARED = "declared",
}

/**
 * What a texture's descriptor says about its bump, as the engine reads it.
 *
 * Every variant but [`Self::Declared`] renders flat, and they are six different things an author did. Collapsing them
 * into "no bump" is what leaves a modder opening a hex editor: a descriptor that looks complete and is skipped for
 * its type, and a descriptor that is simply absent, are the same surface in the viewport and opposite fixes.
 */
export type XrayMaterialDeclaration =
  /** No `.thm` sits beside the texture in any searched root. */
  | { kind: "noDescriptor" }
  /** A `.thm` was located and could not be read as one. */
  | { kind: "unreadable"; reason: string }
  /**
   * The descriptor's texture type is one `LoadTHM` skips whole (`TextureDescrManager.cpp`), so whatever its bump
   * chunk declares is never read. `declared_bump` is that chunk's used name, when it has one, so the panel can say
   * the declaration is fine and the type is not.
   */
  | { kind: "typeDisqualified"; textureType: number; label: string; declaredBump: string | null }
  /** The descriptor carries no bump chunk at all. */
  | { kind: "noBumpChunk" }
  /** The bump chunk's mode is `none`, or the reserved value the engine clamps to it (`ETextureParams.cpp:77`). */
  | { kind: "disabled"; mode: number }
  /** The mode asks for a bump and the name is empty, so `bump_exist()` is false and the flat shader is selected. */
  | { kind: "emptyName"; mode: XrayBumpMode }
  /** A bump the renderer will try to bind. */
  | { kind: "declared"; mode: XrayBumpMode; name: string };

/** The material the renderer builds for one texture, resolved. */
export type XrayMaterialDescriptor = {
  /** The `.thm` the declaration was read from, a level's own over the shared one, or `None` when no root holds one. */
  descriptor: XrayAsset | null;
  declaration: XrayMaterialDeclaration;
  /** The bound pair, present exactly when the declaration is [`XrayMaterialDeclaration::Declared`]. */
  bump: XrayMaterialBump | null;
  outcome: XrayBumpOutcome;
  /**
   * The detail association the descriptor names, when the type gate lets the engine read it and it names one; the
   * shared descriptor's live one where a level's names none.
   */
  detail: XrayMaterialDetail | null;
  /**
   * The lighting model the texture's surfaces shade with, `m_material`: its class plus its weight, or the engine's
   * one where no descriptor is read (`TextureDescrManager.cpp`).
   */
  material: number | null;
};

/** The detail texture a descriptor names, and whether the engine applies it. */
export type XrayMaterialDetail = {
  /** Detail texture path without extension, engine-style, verbatim from the chunk. */
  name: string;
  scale: number | null;
  /**
   * `None` when the name is authored but neither detail flag is set, which the engine treats as no association
   * (`TextureDescrManager.cpp`). Reported rather than dropped, because dead authoring is a thing to fix.
   */
  usage: XrayDetailUsage | null;
};

/** Every `kind` the `XraySurfaceDeclaration` union is told apart by, so a switch or a comparison names one. */
export enum EXraySurfaceDeclaration {
  /** The surface names no shader at all, so there is nothing to look up. */
  UNDECLARED = "undeclared",
  /** No `shaders.xr` in any searched root, so nothing can be said about any surface of this model. */
  NO_LIBRARY = "noLibrary",
  /** A library was located and could not be read as one. */
  UNREADABLE = "unreadable",
  /** The library holds no blender of that name. */
  UNDEFINED = "undefined",
  /**
   * A blender whose class this crate does not derive a draw mode for, such as a particle or screen space class a
   * mesh has no business naming, or one a mod's renderer added.
   */
  UNMODELLED = "unmodelled",
  /**
   * A renderer shader script, which the engine looks up before the library and uses instead of it when it is
   * there (`CResourceManager::Create` asks `_lua_HasShader` first).
   */
  SCRIPTED = "scripted",
  /** A blender whose class decides the surface from the knobs below. */
  DESCRIBED = "described",
}

/** What the shader library says about a surface, as the renderer would read it. */
export type XraySurfaceDeclaration =
  /** The surface names no shader at all, so there is nothing to look up. */
  | { kind: "undeclared" }
  /** No `shaders.xr` in any searched root, so nothing can be said about any surface of this model. */
  | { kind: "noLibrary" }
  /** A library was located and could not be read as one. */
  | { kind: "unreadable"; reason: string }
  /** The library holds no blender of that name. */
  | { kind: "undefined" }
  /**
   * A blender whose class this crate does not derive a draw mode for, such as a particle or screen space class a
   * mesh has no business naming, or one a mod's renderer added.
   */
  | { kind: "unmodelled"; class: string }
  /**
   * A renderer shader script, which the engine looks up before the library and uses instead of it when it is
   * there (`CResourceManager::Create` asks `_lua_HasShader` first).
   */
  | {
      kind: "scripted";
      /** Logical path of the script the pass was read from, so a reader can open the same file. */
      script: string;
      /** The pass the engine compiles as the base element, named by its function. */
      function: string;
      /** The vertex program that pass begins, `water_soft` and its kin, which says what shades it. */
      program: string;
      /** Whether the pass is composited rather than written. */
      isBlended: boolean;
      /** Whether the pass asks for an alpha test, which DX10 and DX11 grant only where the pixel shader calls `clip`. */
      isAlphaTested: boolean;
      /** Whether the pass writes depth, which a mark laid on a wall does not. */
      isDepthWritten: boolean;
      /** Whether the pass is a wall mark, which the engine draws with a depth bias of its own. */
      isWallmark: boolean;
    }
  /** A blender whose class decides the surface from the knobs below. */
  | {
      kind: "described";
      /** The class tag, as `Blender_CLSID.h` spells it: `MODEL`, `MODELEbB`, `LM_AREF`. */
      class: string;
      /**
       * The class's own alpha switch, or `None` for a class that writes none: one drawn by its blending token, or
       * always opaque.
       */
      isAlphaUsed: boolean | null;
      /**
       * The authored `Alpha ref`, the value its class starts from where the file omits it, or `None` for a class that
       * writes none.
       */
      alphaReference: number | null;
      /** `Strict sorting`, which every class writes and which pushes a model surface out of the deferred path. */
      isStrictSorting: boolean;
    };

/** How the renderer draws one surface, resolved from the shader name it declares and the textures it dresses with. */
export type XraySurfaceDescriptor = {
  /** The shader the surface named, as its level or mesh spells it, or `None` where it named none. */
  shader: string | null;
  /** The textures the entry dresses with, in the order it names them: the base, then whatever its class binds. */
  textures: Array<string>;
  /**
   * The file the answer was read from: the renderer script a scripted shader is, or else the `shaders.xr` asked for
   * its blender. `None` when the surface names no shader, or no root holds a library to ask.
   */
  library: XrayAsset | null;
  declaration: XraySurfaceDeclaration;
  /**
   * What to draw. Always answerable: a surface nothing could be read for is drawn the way the DX11 renderer draws a
   * shader it could not resolve, by `stub_default.s`, which is opaque.
   */
  draw: XraySurfaceDraw;
  /**
   * The detail texture modulating its diffuse, `None` for a class the engine never details, a base texture whose
   * descriptor associates none, or a blended surface, whose forward pass samples its base alone.
   */
  detail: XraySurfaceDetail | null;
  /** The four details and mask a terrain class lays over its base instead, `None` for any other class. */
  terrain: XraySurfaceTerrain | null;
  /**
   * The texture files a scripted surface binds by sampler, in every element the renderer compiles for it; none for a
   * surface the blender library describes, whose class binds by slot.
   */
  samplers: Array<XraySurfaceSampler>;
  /** The bump pair its base texture's descriptor declares, for a class that binds one on a deferred pass. */
  bump: XrayMaterialBump | null;
  /** The lighting model its base texture's descriptor sets, `m_material`. */
  material: number | null;
  /**
   * The cube an environment-mapped class mixes its base toward where its alpha is thin, `oT2_Name`; `None` for a
   * class binding none.
   */
  environment: string | null;
  /** Whether its base is sampled clamped to the edge rather than wrapped, `Texture clamp`. */
  isTextureClamped: boolean;
  /** Whether it also draws into the distortion target, by a script's `l_special` pass marked `distort(true)`. */
  isDistorting: boolean;
  /**
   * The light it fills where it is self-lit, a script's base pass marked `emissive(true)` with an `l_special` pass to
   * fill the light it gathers; `None` for a surface lit as any other.
   */
  emission: XraySurfaceEmission | null;
  /**
   * How a script's base pass draws it unlit, faded by how it faces the eye (`models\xdistort*`); `None` for a surface
   * drawn any other way.
   */
  fade: XraySurfaceFade | null;
  /**
   * Whether it casts no shadow: a script declaring no `l_point`, which the deferred renderers compile its shadow element
   * from, leaving it out of every shadow map.
   */
  isShadowless: boolean;
  /** `B_TREE`'s `Object LOD`: an object the level stores as a tree, drawn by `tree_s`, which the wind leaves standing. */
  isObjectLod: boolean;
};

/** The detail texture a surface modulates its diffuse with, and how densely it is laid over it. */
export type XraySurfaceDetail = {
  /** Detail texture reference, engine-style, without extension. */
  reference: string;
  /** Times it repeats across the surface's base coordinate, `dt_params.xyz` (`TextureDescrManager.cpp`). */
  scale: number | null;
  /**
   * The bump pair the detail texture's own descriptor names, added to the surface's where its usage bumps and the
   * surface binds a pair of its own (`uber_deffer.cpp`, `_db`); `None` otherwise.
   */
  bump: XrayMaterialBump | null;
};

/** Every `kind` the `XraySurfaceDraw` union is told apart by, so a switch or a comparison names one. */
export enum EXraySurfaceDraw {
  /** Alpha is not read: whatever the texture carries in its fourth channel is ignored, and every texel is drawn. */
  OPAQUE = "opaque",
  /** Texels below the reference are killed and the rest are drawn opaque, in the g-buffer pass. */
  ALPHA_TESTED = "alphaTested",
  /** Drawn in a forward pass, source alpha over inverse source alpha, testing against the authored reference. */
  BLENDED = "blended",
  /**
   * Added to what is behind it, which is how a glow lights the air rather than covering it. `is_weighted` is a source
   * factor of its own alpha (`ALPHA-ADD`, `blend(srcalpha, one)`) rather than one (`ADD`, `blend(one, one)`).
   */
  ADDED = "added",
  /**
   * Multiplied into what is behind it, which is how a decal darkens the surface it is laid on rather than replacing
   * it. `is_doubled` is `MUL_2X`, whose destination factor is the source colour rather than zero.
   */
  MULTIPLIED = "multiplied",
  /**
   * Composited by an equation that keeps the destination and discards the source, so the surface contributes
   * nothing at all.
   */
  INVISIBLE = "invisible",
  /**
   * Water, by a `water` program: reflecting the sky, rippled and distorting what is behind it. `is_soft` is one that
   * blends, over the depth behind it, as vanilla's `water_soft` and every extended tree program does; plain `water` is
   * whole.
   */
  WATER = "water",
}

/** How the renderer draws a surface once its blender is compiled. */
export type XraySurfaceDraw =
  /** Alpha is not read: whatever the texture carries in its fourth channel is ignored, and every texel is drawn. */
  | { kind: "opaque" }
  /** Texels below the reference are killed and the rest are drawn opaque, in the g-buffer pass. */
  | { kind: "alphaTested"; reference: number }
  /** Drawn in a forward pass, source alpha over inverse source alpha, testing against the authored reference. */
  | { kind: "blended"; reference: number }
  /**
   * Added to what is behind it, which is how a glow lights the air rather than covering it. `is_weighted` is a source
   * factor of its own alpha (`ALPHA-ADD`, `blend(srcalpha, one)`) rather than one (`ADD`, `blend(one, one)`).
   */
  | { kind: "added"; reference: number; isWeighted: boolean }
  /**
   * Multiplied into what is behind it, which is how a decal darkens the surface it is laid on rather than replacing
   * it. `is_doubled` is `MUL_2X`, whose destination factor is the source colour rather than zero.
   */
  | { kind: "multiplied"; isDoubled: boolean }
  /**
   * Composited by an equation that keeps the destination and discards the source, so the surface contributes
   * nothing at all.
   */
  | { kind: "invisible" }
  /**
   * Water, by a `water` program: reflecting the sky, rippled and distorting what is behind it. `is_soft` is one that
   * blends, over the depth behind it, as vanilla's `water_soft` and every extended tree program does; plain `water` is
   * whole.
   */
  | { kind: "water"; isSoft: boolean };

/**
 * The light a self-lit surface's special pass fills where it stands, which every light then adds to: a script whose
 * base pass says `emissive(true)` and whose `l_special` pass begins one of the engine's emissive programs.
 */
export enum EXraySurfaceEmission {
  /**
   * `accum_emissive.ps`, `models\selflight`'s: sixteen in every channel, its specular too, which washes its albedo
   * white wherever the colour is not already one of its own.
   */
  BRIGHT = "bright",
  /** `accum_emissivel.ps`, `models\selflightl`'s: one in colour and none in specular, which shows its albedo as it is. */
  DIM = "dim",
}

/** Every `EXraySurfaceEmission` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XraySurfaceEmission = `${EXraySurfaceEmission}`;

/**
 * How a script's base pass draws a model unlit and faded by how it faces the eye: `model_distort` or
 * `model_distort_inv` colouring each vertex by its fade, into a particle program that draws by it.
 */
export type XraySurfaceFade = {
  /**
   * Whether it fades in where it faces the eye, `|dot(view, normal)|` (`model_distort_inv`), rather than at its rim,
   * `1 - |dot(view, normal)|` (`model_distort`).
   */
  isFacing: boolean;
  /**
   * Whether it draws its faded alpha alone, a grey in every channel (`particle_alphaonly`), rather than its texel times
   * the fade (`particle`, `particle_hard`).
   */
  isAlphaOnly: boolean;
};

/** A texture file a surface's script binds to one of its samplers. */
export type XraySurfaceSampler = {
  /** The script function whose pass binds it: `normal` for the surface itself, `l_special` for its distortion. */
  element: string;
  /** The sampler's name in the shader, `s_nmap` and its kin. */
  name: string;
  /** Texture reference, engine-style, without extension. */
  texture: string;
};

/**
 * What `B_BmmD` lays over a terrain's base under the deferred renderers (`Blender_BmmD_deferred.cpp`): four details
 * and their bumps, weighed by the four channels of a mask beside the base.
 */
export type XraySurfaceTerrain = {
  /** The mask, the base's reference with `_mask` after it. */
  mask: string;
  /** The details its red, green, blue and alpha weigh, `R2-R` to `R2-A`. */
  layers: [XraySurfaceTerrainLayer, XraySurfaceTerrainLayer, XraySurfaceTerrainLayer, XraySurfaceTerrainLayer];
};

/** One of the four details a terrain lays over its base where its mask's channel says, with the bump it is lit by. */
export type XraySurfaceTerrainLayer = {
  /** Detail texture reference, engine-style, without extension. */
  reference: string;
  /** Its bump, the reference with `_bump` after it. */
  bump: string;
};
