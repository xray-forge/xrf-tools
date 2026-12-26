import { describe, expect, it } from "@jest/globals";
import { RenderResult } from "@testing-library/react";

import { renderWithTheme } from "#/testing/render";

import { TViewportOverlayCorner, ViewportOverlay } from "./ViewportOverlay";

function renderOverlay(corner: TViewportOverlayCorner = "top-left"): RenderResult {
  return renderWithTheme(<ViewportOverlay corner={corner}>31 fps</ViewportOverlay>);
}

describe("ViewportOverlay", () => {
  it("draws what it was given", () => {
    expect(renderOverlay().getByText("31 fps")).toBeInTheDocument();
  });

  // A readout that took pointer events would block the camera drag, and a selectable one would highlight its text.
  it("is inert", () => {
    const overlay: HTMLElement = renderOverlay().getByTestId("viewport-overlay");

    expect(overlay.className).toContain("pointer-events-none");
    expect(overlay.className).toContain("select-none");
  });

  // The status bar and panels show the same facts in a readable form.
  it("is not announced, since the readable copy lives elsewhere", () => {
    expect(renderOverlay().getByTestId("viewport-overlay")).toHaveAttribute("aria-hidden", "true");
  });

  it("sits in the corner it was asked for", () => {
    // Rendered one at a time, because both overlays have the same test id.
    expect(renderOverlay("bottom-right").getByTestId("viewport-overlay").className).toContain("bottom-2 right-2");
    expect(renderOverlay("top-left").getAllByTestId("viewport-overlay").pop()?.className).toContain("top-2 left-2");
  });
});
