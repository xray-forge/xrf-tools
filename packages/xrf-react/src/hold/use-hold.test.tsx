import { describe, expect, it, jest } from "@jest/globals";
import { createEvent, fireEvent, render, RenderResult } from "@testing-library/react";
import { ReactElement } from "react";

import { useHold } from "./use-hold";

function HoldButton({ onChange }: { onChange: (isHeld: boolean) => void }): ReactElement {
  return <button {...useHold(onChange)} />;
}

/** A press of a pointer, whose button jsdom leaves out. */
function press(element: HTMLElement, button: number): void {
  const event: Event = createEvent.pointerDown(element);

  Object.defineProperty(event, "button", { value: button });
  fireEvent(element, event);
}

function renderButton(): { button: HTMLElement; onChange: jest.Mock; unmount: RenderResult["unmount"] } {
  const onChange = jest.fn();
  const { getByRole, unmount } = render(<HoldButton onChange={onChange} />);
  const button: HTMLElement = getByRole("button");

  button.setPointerCapture = () => undefined;

  return { button, onChange, unmount };
}

describe("useHold", () => {
  it("holds from the main button's press until its pointer is let go", () => {
    const { button, onChange } = renderButton();

    press(button, 2);
    expect(onChange).not.toHaveBeenCalled();

    press(button, 0);
    fireEvent.lostPointerCapture(button);

    expect(onChange.mock.calls).toEqual([[true], [false]]);
  });

  it("holds by a key once however often it repeats, and lets go where the focus leaves", () => {
    const { button, onChange } = renderButton();

    fireEvent.keyDown(button, { key: "Tab" });
    fireEvent.keyDown(button, { key: " " });
    fireEvent.keyDown(button, { key: " " });
    fireEvent.keyUp(button, { key: " " });
    fireEvent.keyDown(button, { key: "Enter" });
    fireEvent.blur(button);

    expect(onChange.mock.calls).toEqual([[true], [false], [true], [false]]);
  });

  it("lets go where it unmounts held", () => {
    const { button, onChange, unmount } = renderButton();

    fireEvent.keyDown(button, { key: " " });
    unmount();

    expect(onChange.mock.calls).toEqual([[true], [false]]);
  });
});
