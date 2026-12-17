import { beforeEach, describe, expect, it } from "@jest/globals";
import { createEvent, fireEvent } from "@testing-library/react";
import { Container } from "@wirestate/core";

import { renderWithProviders } from "@/fixtures/utils/render";
import { mockVisualIconContainer } from "@/tools/visuals-explorer/fixtures/visual-icon.mocks";
import { DEFAULT_VISUAL_ICON_SETTINGS } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";

import { VisualIconDragArea } from "./VisualIconDragArea";

/** Sends one pointer event, whose coordinates jsdom's own `PointerEvent` does not carry. */
function sendPointer(
  element: HTMLElement,
  type: "lostPointerCapture" | "pointerDown" | "pointerMove",
  values: Partial<Pick<PointerEvent, "button" | "clientX" | "clientY" | "shiftKey">> = {}
): void {
  const event: Event = createEvent[type](element);

  for (const [key, value] of Object.entries({ button: 0, pointerId: 1, ...values })) {
    Object.defineProperty(event, key, { value });
  }

  fireEvent(element, event);
}

function renderArea(): { area: HTMLElement; service: VisualIconService } {
  const container: Container = mockVisualIconContainer();
  const { getByTestId } = renderWithProviders(<VisualIconDragArea />, { container });
  const area: HTMLElement = getByTestId("visual-icon-drag-area");

  // jsdom has no pointer capture implementation.
  area.setPointerCapture = () => undefined;

  return { area, service: container.get(VisualIconService) };
}

describe("VisualIconDragArea", () => {
  beforeEach(() => localStorage.clear());

  it("turns the model while dragged, from where the drag began, and stops once let go", () => {
    const { area, service } = renderArea();
    const { pitch, yaw } = DEFAULT_VISUAL_ICON_SETTINGS;

    sendPointer(area, "pointerMove", { clientX: 500, clientY: 500 });
    expect(service.settings).toEqual(DEFAULT_VISUAL_ICON_SETTINGS);

    sendPointer(area, "pointerDown", { clientX: 100, clientY: 100 });
    sendPointer(area, "pointerMove", { clientX: 105, clientY: 105 });
    sendPointer(area, "pointerMove", { clientX: 110, clientY: 105 });
    expect(service.settings).toEqual({ ...DEFAULT_VISUAL_ICON_SETTINGS, pitch: pitch + 2, yaw: yaw - 4 });

    sendPointer(area, "lostPointerCapture");
    sendPointer(area, "pointerMove", { clientX: 300, clientY: 300 });
    expect(service.settings.yaw).toBe(yaw - 4);
  });

  it("moves the key light alone with Shift held", () => {
    const { area, service } = renderArea();
    const { look, ...rest } = DEFAULT_VISUAL_ICON_SETTINGS;

    sendPointer(area, "pointerDown", { clientX: 0, clientY: 0, shiftKey: true });
    sendPointer(area, "pointerMove", { clientX: 60, clientY: 0 });

    expect(service.settings).toMatchObject({ ...rest, look: { fill: look.fill, rim: look.rim } });
    expect(service.settings.look.key).not.toEqual(look.key);
  });
});
