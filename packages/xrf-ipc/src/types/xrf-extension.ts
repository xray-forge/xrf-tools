// Auto-generated rust bindings. Do not edit it manually.

/**
 * File extension that X-Ray game data or XRF tooling ships, one variant per spelling on disk.
 *
 * Each serialized name is the exact spelling, such as `ps_static`, which a case convention would change.
 */
export enum EXrayExtension {
  AI = "ai",
  ANM = "anm",
  ANM1 = "anm1",
  BAT = "bat",
  BMP = "bmp",
  C_FORM = "cform",
  CMD = "cmd",
  CS = "cs",
  DDS = "dds",
  DETAILS = "details",
  DM = "dm",
  DS = "ds",
  EFD = "efd",
  ENV_MOD = "env_mod",
  FLAC = "flac",
  FOG_VOL = "fog_vol",
  GAME = "game",
  GEOM = "geom",
  GEOM_X = "geomx",
  GS = "gs",
  H = "h",
  /** D3D11 shader source, which some trees ship loose in `shaders\d3d11\` beside the older `.ps` and `.vs` pairs. */
  HLSL = "hlsl",
  HOM = "hom",
  HS = "hs",
  HTM = "htm",
  HTML = "html",
  INI = "ini",
  /** Second spelling of `jpg`; both are read, since a picture's decoder is picked by its extension. */
  JPEG = "jpeg",
  JPG = "jpg",
  JSON = "json",
  LIGHTS = "lights",
  LOG = "log",
  LTX = "ltx",
  LUA = "lua",
  MD = "md",
  /** Editable object of the SDK, the source of an OGF; `xray-object-rawdata` compiles and decompiles it. */
  OBJECT = "object",
  OGF = "ogf",
  OGG = "ogg",
  OGM = "ogm",
  OMF = "omf",
  PNG = "png",
  PPE = "ppe",
  PS = "ps",
  PS_STATIC = "ps_static",
  PY = "py",
  S = "s",
  /** Shader source beside `s` in a shaders tree; the trailing underscore is part of the spelling. */
  S_ = "s_",
  SCRIPT = "script",
  SEQ = "seq",
  /** File beside `seq` in the same trees, with the trailing underscore of `s_`. */
  SEQ_ = "seq_",
  SND_STATIC = "snd_static",
  /** Sound occlusion mesh of a level, beside `hom`. */
  SOM = "som",
  SPAWN = "spawn",
  TGA = "tga",
  THM = "thm",
  /**
   * XRF source of a generated config. `xrf-ltx` looks for it beside an absent `.ltx` to tell an unbuilt config from a
   * missing one.
   */
  TS = "ts",
  /** Plain notes, which vanilla ships beside its configs. */
  TXT = "txt",
  VS = "vs",
  WALLMARKS = "wallmarks",
  WAV = "wav",
  XML = "xml",
  /** Shader library container, used only by `shaders.xr`. */
  XR = "xr",
}

/** Every `EXrayExtension` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayExtension = `${EXrayExtension}`;
