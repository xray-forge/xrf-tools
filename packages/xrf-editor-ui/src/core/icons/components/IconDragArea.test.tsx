import { describe, expect, it } from "@jest/globals";
import { createEvent, fireEvent, render } from "@testing-library/react";
import { ReactElement, useState } from "react";

import { DEFAULT_ICON_SETTINGS, IIconSettings } from "@/core/icons/lib/icon-settings";

import { IconDragArea } from "./IconDragArea";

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

/** The area over settings of its own, as they last were. */
function renderArea(): { area: HTMLElement; held: { settings: IIconSettings } } {
  const held: { settings: IIconSettings } = { settings: DEFAULT_ICON_SETTINGS };

  function Held(): ReactElement {
    const [settings, setSettings] = useState<IIconSettings>(DEFAULT_ICON_SETTINGS);

    held.settings = settings;

    return (
      <IconDragArea
        settings={settings}
        onChange={(change: Partial<IIconSettings>) => setSettings((previous) => ({ ...previous, ...change }))}
      />
    );
  }

  const area: HTMLElement = render(<Held />).getByTestId("icon-drag-area");

  // jsdom has no pointer capture implementation.
  area.setPointerCapture = () => undefined;

  return { area, held };
}

describe("IconDragArea", () => {
  it("turns the model while dragged, from where the drag began, and stops once let go", () => {
    const { area, held } = renderArea();
    const { pitch, yaw } = DEFAULT_ICON_SETTINGS;

    sendPointer(area, "pointerMove", { clientX: 500, clientY: 500 });
    expect(held.settings).toEqual(DEFAULT_ICON_SETTINGS);

    sendPointer(area, "pointerDown", { clientX: 100, clientY: 100 });
    sendPointer(area, "pointerMove", { clientX: 105, clientY: 105 });
    sendPointer(area, "pointerMove", { clientX: 110, clientY: 105 });
    expect(held.settings).toEqual({ ...DEFAULT_ICON_SETTINGS, pitch: pitch + 2, yaw: yaw - 4 });

    sendPointer(area, "lostPointerCapture");
    sendPointer(area, "pointerMove", { clientX: 300, clientY: 300 });
    expect(held.settings.yaw).toBe(yaw - 4);
  });

  it("moves the key light alone with Shift held", () => {
    const { area, held } = renderArea();
    const { look, ...rest } = DEFAULT_ICON_SETTINGS;

    sendPointer(area, "pointerDown", { clientX: 0, clientY: 0, shiftKey: true });
    sendPointer(area, "pointerMove", { clientX: 60, clientY: 0 });

    expect(held.settings).toMatchObject({ ...rest, look: { fill: look.fill, rim: look.rim } });
    expect(held.settings.look.key).not.toEqual(look.key);
  });
});
