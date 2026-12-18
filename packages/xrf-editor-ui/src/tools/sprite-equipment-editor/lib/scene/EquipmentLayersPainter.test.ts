import { describe, expect, it, jest } from "@jest/globals";

import { mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import { IEquipmentLayersFrame, paintEquipmentLayers } from "./EquipmentLayersPainter";

/** A decoded image, whose own pixels jsdom does not count. */
function mockImage(width: number, height: number): HTMLImageElement {
  return Object.defineProperties(new Image(width, height), {
    naturalHeight: { value: height },
    naturalWidth: { value: width },
  });
}

/** Two layers of one cell twice as fine as the content, the second past the right edge until the view moves. */
function mockFrame(scale: number): IEquipmentLayersFrame {
  return {
    cellSize: 50,
    picture: {
      cellSize: 100,
      holes: [],
      image: new Image(1000, 100),
      layers: [
        { cells: mockRect(), crop: null, image: mockImage(100, 100) },
        { cells: mockRect({ x: 9 }), crop: null, image: mockImage(100, 100) },
      ],
    },
    transform: { offsetX: 10, offsetY: 0, scale },
    viewport: { height: 100, width: 400 },
  };
}

function mockContext(): CanvasRenderingContext2D {
  return { clearRect: jest.fn(), drawImage: jest.fn() } as unknown as CanvasRenderingContext2D;
}

describe("paintEquipmentLayers", () => {
  it("draws each layer on screen in its cells, in place of what was there", () => {
    const context: CanvasRenderingContext2D = mockContext();
    const frame: IEquipmentLayersFrame = mockFrame(1);

    paintEquipmentLayers(context, frame);

    expect(jest.mocked(context.clearRect).mock.calls).toEqual([[10, 0, 50, 50]]);
    expect(jest.mocked(context.drawImage).mock.calls).toEqual([
      [frame.picture.layers[0].image, 0, 0, 100, 100, 10, 0, 50, 50],
    ]);
  });

  it("draws a layer cut from a whole sheet from its cells there", () => {
    const context: CanvasRenderingContext2D = mockContext();
    const frame: IEquipmentLayersFrame = mockFrame(1);
    const sheet: HTMLImageElement = frame.picture.image;

    paintEquipmentLayers(context, {
      ...frame,
      picture: { ...frame.picture, layers: [{ cells: mockRect({ x: 1 }), crop: mockRect({ x: 4 }), image: sheet }] },
    });

    expect(jest.mocked(context.drawImage).mock.calls).toEqual([[sheet, 400, 0, 100, 100, 60, 0, 50, 50]]);
  });

  it("smooths an image until its own pixels are larger than the screen's", () => {
    const context: CanvasRenderingContext2D = mockContext();

    paintEquipmentLayers(context, mockFrame(2));
    expect(context.imageSmoothingEnabled).toBe(true);

    paintEquipmentLayers(context, mockFrame(3));
    expect(context.imageSmoothingEnabled).toBe(false);
  });
});
