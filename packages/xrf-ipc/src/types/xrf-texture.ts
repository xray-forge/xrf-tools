// Auto-generated rust bindings. Do not edit it manually.

/**
 * Format of both halves of a bump pair.
 *
 * Both formats keep alpha at full precision, which the normal's `x` in the first half and the height in the second
 * need; BC1 keeps one bit of alpha and BC2 four. The second half's error plane is measured against the encoded first
 * half, so the halves always share a format.
 */
export enum EGenerateBumpFormat {
  /** DXT5, which `DXTCompressBump` writes and both DX9 and DX11 load. */
  BC3 = "bc3",
  /** BC7, which loses less of the normals but which D3DX9, and so the DX9 renderer, cannot load. */
  BC7 = "bc7",
}

/** Every `EGenerateBumpFormat` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type GenerateBumpFormat = `${EGenerateBumpFormat}`;

/** Size and format of a picture a webview can render, read from its header alone. */
export type ImageShape = {
  width: number;
  height: number;
  /** Format recognised from the bytes, whatever the file's name says. */
  format: string;
};

/** Format offered for writing a texture. */
export enum ETextureEncodingFormat {
  BC1 = "bc1",
  BC2 = "bc2",
  BC3 = "bc3",
  RGBA8 = "rgba8",
  BC7 = "bc7",
}

/** Every `ETextureEncodingFormat` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureEncodingFormat = `${ETextureEncodingFormat}`;

/** Encoder effort, which trades time for fidelity. */
export enum ETextureEncodingQuality {
  FAST = "fast",
  NORMAL = "normal",
  /** Default, because it is cheap for every format but BC7. */
  SLOW = "slow",
}

/** Every `ETextureEncodingQuality` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TextureEncodingQuality = `${ETextureEncodingQuality}`;
