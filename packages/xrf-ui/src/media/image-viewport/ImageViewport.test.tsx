import { afterEach, beforeEach, describe, expect, it } from "@jest/globals";
import { act, fireEvent, RenderResult } from "@testing-library/react";
import { IPanZoomPoint, IPanZoomTransform } from "@xrf/math";
import { Maybe, Nullable } from "@xrf/types";

import { renderWithTheme } from "#/testing/render";

import { ImageViewport } from "./ImageViewport";
import { PanZoomController } from "./pan-zoom-controller";

/** The picture under test, wider than it is tall so a fit letterboxes it and the centring is visible. */
const WIDTH: number = 1024;
const HEIGHT: number = 512;

/** What 1024x512 fits to in an 800x600 pane: the width binds, and the 400px of height left over is split evenly. */
const FITTED: IPanZoomTransform = { scale: 0.78125, offsetX: 0, offsetY: 100 };

/** What every mounted element reports, since jsdom lays nothing out and answers zero for both dimensions. */
let laidOut = { width: 800, height: 600 };

/** The observer's callback, so a test can resize the viewport the way a window does. */
let notify: Nullable<() => void> = null;

class TestResizeObserver {
  public constructor(callback: () => void) {
    notify = callback;
  }

  public observe(): void {}

  public unobserve(): void {}

  public disconnect(): void {
    notify = null;
  }
}

/**
 * Mounts a viewport over the picture under test.
 *
 * @returns The render, and the box that takes the gestures.
 */
function renderViewport(): { viewport: HTMLElement; render: RenderResult } {
  const render: RenderResult = renderWithTheme(
    <ImageViewport src={"texture.png"} alt={"texture"} width={WIDTH} height={HEIGHT} />
  );

  return { viewport: render.getByAltText("texture").parentElement as HTMLElement, render };
}

/**
 * Reads where the picture currently sits.
 *
 * @param render - Render holding the picture.
 * @returns The transform it is drawn with.
 */
function readTransform(render: RenderResult): IPanZoomTransform {
  const written: string = getComputedStyle(render.getByAltText("texture")).transform;
  const numbers: Array<number> = (written.match(/-?[\d.]+/g) ?? []).map(Number);

  return { offsetX: numbers[0], offsetY: numbers[1], scale: numbers[2] };
}

/**
 * Resizes every mounted element, the way a maximise or a fullscreen toggle does.
 *
 * @param width - New width in css pixels.
 * @param height - New height in css pixels.
 */
function resize(width: number, height: number): void {
  act(() => {
    laidOut = { width, height };
    notify?.();
  });
}

/**
 * Drags across the viewport, in one move.
 *
 * @param viewport - Box taking the gesture.
 * @param deltaX - Horizontal movement in viewport pixels.
 * @param deltaY - Vertical movement in viewport pixels.
 */
function drag(viewport: HTMLElement, deltaX: number, deltaY: number): void {
  fireEvent.mouseDown(viewport, { clientX: 100, clientY: 100 });
  fireEvent.mouseMove(viewport, { clientX: 100 + deltaX, clientY: 100 + deltaY });
  fireEvent.mouseUp(viewport);
}

describe("ImageViewport", () => {
  beforeEach(() => {
    laidOut = { width: 800, height: 600 };
    notify = null;

    Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, get: () => laidOut.width });
    Object.defineProperty(HTMLElement.prototype, "clientHeight", { configurable: true, get: () => laidOut.height });

    // jsdom lays nothing out and answers an empty rect, which would put every reported point at the content's centre.
    HTMLElement.prototype.getBoundingClientRect = function getBoundingClientRect(): DOMRect {
      return { x: 0, y: 0, left: 0, top: 0, right: laidOut.width, bottom: laidOut.height, ...laidOut } as DOMRect;
    };

    global.ResizeObserver = TestResizeObserver as unknown as typeof ResizeObserver;
  });

  afterEach(() => {
    Reflect.deleteProperty(HTMLElement.prototype, "clientWidth");
    Reflect.deleteProperty(HTMLElement.prototype, "clientHeight");
    Reflect.deleteProperty(HTMLElement.prototype, "getBoundingClientRect");
  });

  it("opens the picture fitted and centred", () => {
    const { render } = renderViewport();

    expect(readTransform(render)).toEqual(FITTED);
  });

  it("re-fits an untouched picture into the size the window becomes", () => {
    const { render } = renderViewport();

    resize(1600, 900);

    // A fit is a rule and not a snapshot, so a maximised window shows the picture larger and still centred, rather
    // than the same crop left behind in a corner.
    expect(readTransform(render)).toEqual({ scale: 1, offsetX: 800 - WIDTH / 2, offsetY: 450 - HEIGHT / 2 });
  });

  it("leaves a picture someone placed exactly where they left it", () => {
    const { render, viewport } = renderViewport();

    drag(viewport, 50, -30);

    const placed: IPanZoomTransform = readTransform(render);

    expect(placed.offsetX).toBeCloseTo(FITTED.offsetX + 50);
    expect(placed.offsetY).toBeCloseTo(FITTED.offsetY - 30);

    resize(1600, 900);

    const resized: IPanZoomTransform = readTransform(render);

    // The whole point: the centre of the pane moved by (400, 150) and the picture went with it, at the magnification
    // it was left at. Holding the css offset instead is what walked the picture out of the pane on every toggle.
    expect(resized.scale).toBe(placed.scale);
    expect(resized.offsetX).toBeCloseTo(placed.offsetX + 400);
    expect(resized.offsetY).toBeCloseTo(placed.offsetY + 150);
  });

  it("puts a placed picture back to the fit on request", () => {
    const { render, viewport } = renderViewport();

    drag(viewport, 300, 300);
    fireEvent.click(render.getByLabelText("Reset view"));

    expect(readTransform(render)).toEqual(FITTED);
  });

  it("returns to one to one through the magnification it reports", () => {
    const { render, viewport } = renderViewport();

    drag(viewport, 300, 300);
    fireEvent.click(render.getByLabelText("Actual size"));

    // The readout is the control: one button resets, and the only other thing a person asks a picture for is its own
    // pixels, which is what the number already names.
    expect(readTransform(render).scale).toBe(1);
    expect(render.getByLabelText("Actual size")).toHaveTextContent("100%");
  });

  it("places the picture without restyling it", () => {
    const { render, viewport } = renderViewport();

    const styled: string = render.getByAltText("texture").className;

    drag(viewport, 40, 25);

    // The class is what Emotion mints a css rule for. A transform carried through `sx` mints one per frame of every
    // drag, and the document keeps them, so the style recalculation behind a pan grows for as long as the window is
    // open. The transform is written to the element instead, and the class it is written on never changes.
    expect(render.getByAltText("texture").className).toBe(styled);
    expect(readTransform(render).offsetX).toBeCloseTo(FITTED.offsetX + 40);
  });

  it("moves two viewports sharing one camera together", () => {
    const controller: PanZoomController = new PanZoomController();

    const render: RenderResult = renderWithTheme(
      <>
        <ImageViewport src={"on-disk.png"} alt={"on disk"} width={WIDTH} height={HEIGHT} controller={controller} />
        <ImageViewport
          src={"would-write.png"}
          alt={"would write"}
          width={WIDTH}
          height={HEIGHT}
          controller={controller}
          hasControls={false}
        />
      </>
    );

    const first: HTMLElement = render.getByAltText("on disk").parentElement as HTMLElement;

    fireEvent.mouseDown(first, { clientX: 100, clientY: 100 });
    fireEvent.mouseMove(first, { clientX: 160, clientY: 80 });
    fireEvent.mouseUp(first);

    // Panning one picture of a comparison to a corner and finding the other still centred is the one thing a pair must
    // not do, and neither viewport re-renders to keep up: each writes its own element when the camera moves.
    expect(getComputedStyle(render.getByAltText("would write")).transform).toBe(
      getComputedStyle(render.getByAltText("on disk")).transform
    );
  });

  it("opens the next picture fitted rather than under the last one's camera", () => {
    const { render, viewport } = renderViewport();

    drag(viewport, 600, 400);

    render.rerender(<ImageViewport src={"other.png"} alt={"texture"} width={WIDTH} height={HEIGHT} />);

    // Inheriting the pan would open the next texture somewhere off screen, which reads as a preview that failed.
    expect(readTransform(render)).toEqual(FITTED);
  });
});

describe("ImageViewport annotation", () => {
  beforeEach(() => {
    laidOut = { width: 800, height: 600 };
    notify = null;

    Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, get: () => laidOut.width });
    Object.defineProperty(HTMLElement.prototype, "clientHeight", { configurable: true, get: () => laidOut.height });

    HTMLElement.prototype.getBoundingClientRect = function getBoundingClientRect(): DOMRect {
      return { x: 0, y: 0, left: 0, top: 0, right: laidOut.width, bottom: laidOut.height, ...laidOut } as DOMRect;
    };

    global.ResizeObserver = TestResizeObserver as unknown as typeof ResizeObserver;
  });

  afterEach(() => {
    Reflect.deleteProperty(HTMLElement.prototype, "clientWidth");
    Reflect.deleteProperty(HTMLElement.prototype, "clientHeight");
    Reflect.deleteProperty(HTMLElement.prototype, "getBoundingClientRect");
  });

  it("draws an overlay over the picture without letting it take the gestures", () => {
    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        renderOverlay={() => <div data-testid={"annotation"} />}
      />
    );

    // An overlay that took pointer events would swallow the pan, which is the gesture it is drawn on top of.
    expect(getComputedStyle(render.getByTestId("annotation").parentElement as HTMLElement).pointerEvents).toBe("none");
  });

  it("reports where the pointer is in the picture's own pixels", () => {
    const seen: Array<Nullable<IPanZoomPoint>> = [];

    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        onContentPointerMove={(point: Nullable<IPanZoomPoint>) => seen.push(point)}
      />
    );

    const viewport: HTMLElement = render.getByAltText("texture").parentElement as HTMLElement;

    // The middle of an 800x600 pane showing a fitted 1024x512 picture is the middle of the picture.
    fireEvent.mouseMove(viewport, { clientX: 400, clientY: 300 });

    expect(seen.at(-1)?.x).toBeCloseTo(WIDTH / 2);
    expect(seen.at(-1)?.y).toBeCloseTo(HEIGHT / 2);

    fireEvent.mouseLeave(viewport);

    // Null rather than the last point, so whatever was being highlighted stops being highlighted.
    expect(seen.at(-1)).toBeNull();
  });

  it("reports a click in the picture's own pixels", () => {
    const clicked: Array<IPanZoomPoint> = [];

    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        onContentClick={(point: IPanZoomPoint) => clicked.push(point)}
      />
    );

    const viewport: HTMLElement = render.getByAltText("texture").parentElement as HTMLElement;

    fireEvent.mouseDown(viewport, { clientX: 400, clientY: 300 });
    fireEvent.mouseUp(viewport, { clientX: 400, clientY: 300 });

    expect(clicked).toHaveLength(1);
    expect(clicked[0].x).toBeCloseTo(WIDTH / 2);
    expect(clicked[0].y).toBeCloseTo(HEIGHT / 2);
  });

  it("does not call a pan a click", () => {
    const clicked: Array<IPanZoomPoint> = [];

    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        onContentClick={(point: IPanZoomPoint) => clicked.push(point)}
      />
    );

    const viewport: HTMLElement = render.getByAltText("texture").parentElement as HTMLElement;

    // Every pan ends in a mouse up, so without a travel threshold dragging the picture also selects whatever the
    // pointer happened to stop over.
    drag(viewport, 120, 90);

    expect(clicked).toHaveLength(0);
  });

  it("drags what a press is claimed for through the window in place of a pan, and ends it where it is let go", () => {
    const told: Array<string> = [];
    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        onContentPress={() => ({
          cancel: () => told.push("cancel"),
          end: (point: IPanZoomPoint) => told.push(`end ${Math.round(point.x)}`),
          move: (point: IPanZoomPoint) => told.push(`move ${Math.round(point.x)}`),
        })}
      />
    );
    const viewport: HTMLElement = render.getByAltText("texture").parentElement as HTMLElement;
    const before: IPanZoomTransform = readTransform(render);

    fireEvent.mouseDown(viewport, { button: 0, clientX: 400, clientY: 300 });
    fireEvent.mouseMove(window, { clientX: 500, clientY: 300 });
    fireEvent.mouseUp(window, { clientX: 500, clientY: 300 });

    expect(told).toEqual(["move 640", "end 640"]);
    expect(readTransform(render)).toEqual(before);
  });

  it("cancels a claimed drag let go within the click slop, which is a click, and one Escape stops", () => {
    const told: Array<string> = [];
    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        onContentClick={() => told.push("click")}
        onContentPress={() => ({ cancel: () => told.push("cancel"), end: () => undefined, move: () => undefined })}
      />
    );
    const viewport: HTMLElement = render.getByAltText("texture").parentElement as HTMLElement;

    fireEvent.mouseDown(viewport, { button: 0, clientX: 400, clientY: 300 });
    fireEvent.mouseUp(window, { clientX: 401, clientY: 300 });
    fireEvent.mouseDown(viewport, { button: 0, clientX: 400, clientY: 300 });
    fireEvent.mouseMove(window, { clientX: 500, clientY: 300 });
    fireEvent.keyDown(window, { key: "Escape" });
    fireEvent.mouseUp(window, { clientX: 500, clientY: 300 });

    expect(told).toEqual(["cancel", "click", "cancel"]);
  });

  it("cancels a claimed drag the viewport goes away during, and leaves the window alone after", () => {
    const told: Array<string> = [];
    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        onContentPress={() => ({
          cancel: () => told.push("cancel"),
          end: () => told.push("end"),
          move: () => told.push("move"),
        })}
      />
    );

    fireEvent.mouseDown(render.getByAltText("texture").parentElement as HTMLElement, {
      button: 0,
      clientX: 400,
      clientY: 300,
    });
    render.unmount();
    fireEvent.mouseMove(window, { clientX: 500, clientY: 300 });
    fireEvent.mouseUp(window, { clientX: 500, clientY: 300 });

    expect(told).toEqual(["cancel"]);
  });

  it("shows parts of the picture empty, as the backdrop shows", () => {
    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        holes={[{ height: 50, width: 100, x: 200, y: 50 }]}
      />
    );
    const hole: Maybe<Element> = render.getByAltText("texture").nextElementSibling?.firstElementChild ?? undefined;

    expect(hole).toHaveClass("checkerboard");
    expect(hole).toHaveStyle({ height: "50px", left: "200px", top: "50px", width: "100px" });
  });

  it("lays the picture at its own size within the content, cut where it reaches past it", () => {
    function view(imageWidth: number, imageHeight: number): HTMLElement {
      const render: RenderResult = renderWithTheme(
        <ImageViewport
          src={"texture.png"}
          alt={"texture"}
          width={WIDTH}
          height={HEIGHT}
          imageWidth={imageWidth}
          imageHeight={imageHeight}
        />
      );

      return render.getAllByAltText("texture").at(-1) as HTMLElement;
    }

    expect(view(WIDTH / 2, HEIGHT)).toHaveStyle({ height: `${HEIGHT}px`, width: `${WIDTH / 2}px` });
    expect(view(WIDTH / 2, HEIGHT).style.clipPath).toBe("");
    expect(view(WIDTH + 40, HEIGHT + 10).style.clipPath).toBe("inset(0 40px 10px 0)");
  });

  it("zooms through a camera button without reporting an image click", async () => {
    const clicked: Array<IPanZoomPoint> = [];
    const render: RenderResult = renderWithTheme(
      <ImageViewport
        src={"texture.png"}
        alt={"texture"}
        width={WIDTH}
        height={HEIGHT}
        onContentClick={(point: IPanZoomPoint) => clicked.push(point)}
      />
    );

    const button: HTMLElement = render.getByLabelText("Zoom in");

    await act(async () => {
      fireEvent.mouseDown(button, { clientX: 400, clientY: 300 });
      fireEvent.mouseUp(button, { clientX: 400, clientY: 300 });
      fireEvent.click(button);
    });

    expect(readTransform(render).scale).toBeGreaterThan(FITTED.scale);
    expect(clicked).toHaveLength(0);
  });

  it("does not pan when a drag starts on a camera button", async () => {
    const { render } = renderViewport();

    await act(async () => {
      drag(render.getByLabelText("Zoom in"), 10, 0);
    });

    expect(readTransform(render)).toEqual(FITTED);
  });

  it("smooths a picture finer than the content it is laid out as until its own texels are seen", () => {
    const { render } = renderViewport();
    const picture: HTMLImageElement = render.getByAltText("texture") as HTMLImageElement;

    fireEvent.click(render.getByLabelText("Actual size"));
    fireEvent.click(render.getByLabelText("Zoom in"));
    expect(picture.style.imageRendering).toBe("pixelated");

    Object.defineProperty(picture, "naturalWidth", { value: WIDTH * 4 });
    fireEvent.load(picture);
    expect(picture.style.imageRendering).toBe("auto");
  });
});
