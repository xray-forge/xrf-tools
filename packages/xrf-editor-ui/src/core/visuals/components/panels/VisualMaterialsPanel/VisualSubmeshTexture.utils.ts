import { EVisualTextureState } from "@/core/visuals/lib/visual-texture";

/**
 * Label and severity colour of a texture state.
 */
export interface IVisualTextureStateDescriptor {
  label: string;
  color: "default" | "success" | "warning" | "error";
}

/**
 * Describes a texture state for the panel.
 *
 * A submesh that declares no texture is neutral, while a declared texture that cannot be drawn is a warning or an
 * error. The two look the same in the viewport.
 */
export function describeTextureState(state: EVisualTextureState): IVisualTextureStateDescriptor {
  switch (state) {
    case EVisualTextureState.APPLIED:
      return { color: "success", label: "Applied" };

    case EVisualTextureState.DECODED:
      return { color: "success", label: "Decoded" };

    case EVisualTextureState.LOADING:
      return { color: "default", label: "Loading" };

    case EVisualTextureState.ABSENT:
      return { color: "default", label: "None declared" };

    case EVisualTextureState.UNSUPPORTED_FORMAT:
      return { color: "warning", label: "Format unsupported" };

    case EVisualTextureState.UNRESOLVED:
      return { color: "warning", label: "Not found" };

    case EVisualTextureState.FAILED:
      return { color: "error", label: "Failed" };
  }
}
