import { describe, expect, it } from "@jest/globals";

import { IHeadingPitch } from "#/heading-pitch";
import { toRendererFacing, toRendererSpace, toXrayHeading, toXraySpace } from "#/render-space";

describe("render space", () => {
  it("negates the axis the packer negated, and leaves the other two", () => {
    expect(toXraySpace({ x: -243.75, y: 12.5, z: 87.25 })).toEqual({ x: -243.75, y: 12.5, z: -87.25 });
    expect(toRendererSpace({ x: -243.75, y: 12.5, z: -87.25 })).toEqual({ x: -243.75, y: 12.5, z: 87.25 });
  });

  it("round trips", () => {
    const point = { x: 1.5, y: -2.25, z: 3.75 };

    expect(toRendererSpace(toXraySpace(point))).toEqual(point);
  });

  it("leaves the origin where it is, which is the one place both spaces agree on", () => {
    expect(toXraySpace({ x: 0, y: 0, z: 0 })).toEqual({ x: 0, y: 0, z: 0 });
  });
});

describe("toXrayHeading", () => {
  function facing(heading: number, pitch: number) {
    return toRendererFacing({ heading, pitch });
  }

  function turned(radians: number): number {
    return ((radians % (Math.PI * 2)) + Math.PI * 2) % (Math.PI * 2);
  }

  it("reads back what the engine's setHP writes", () => {
    for (const heading of [0, Math.PI / 4, Math.PI / 2, -Math.PI / 2, 2.5, 3.9]) {
      for (const pitch of [0, 0.4, -0.4, 1.2]) {
        const read: IHeadingPitch = toXrayHeading(facing(heading, pitch));

        expect(read.heading).toBeCloseTo(turned(heading), 5);
        expect(read.pitch).toBeCloseTo(pitch, 5);
      }
    }
  });

  // The engine's own range runs from -pi/2 to 3pi/2.
  it("counts a heading round a full turn rather than about zero", () => {
    expect(toXrayHeading(facing(-0.5, 0)).heading).toBeCloseTo(Math.PI * 2 - 0.5, 5);
  });

  it("faces +z at a heading of zero, in the level's own axes", () => {
    // Renderer `-z` is the level's `+z`.
    expect(toXrayHeading({ x: 0, y: 0, z: -1 }).heading).toBeCloseTo(0);
    expect(toXrayHeading({ x: 0, y: 0, z: 1 }).heading).toBeCloseTo(Math.PI);
  });

  it("reads straight up and straight down without a heading it cannot know", () => {
    expect(toXrayHeading({ x: 0, y: 1, z: 0 })).toEqual({ heading: 0, pitch: Math.PI / 2 });
    expect(toXrayHeading({ x: 0, y: -1, z: 0 })).toEqual({ heading: 0, pitch: -Math.PI / 2 });
  });

  it("does not need a normalized direction", () => {
    expect(toXrayHeading({ x: 0, y: 0, z: -8 }).heading).toBeCloseTo(toXrayHeading({ x: 0, y: 0, z: -1 }).heading);
  });
});

describe("toRendererFacing", () => {
  it("is the heading and pitch the readout states, read back", () => {
    const stated: IHeadingPitch = { heading: 1.78, pitch: -0.38 };
    const read: IHeadingPitch = toXrayHeading(toRendererFacing(stated));

    expect(read.heading).toBeCloseTo(stated.heading);
    expect(read.pitch).toBeCloseTo(stated.pitch);
  });

  it("faces the engine's +z at no heading, which is the renderer's -z", () => {
    const { x, y, z } = toRendererFacing({ heading: 0, pitch: 0 });

    expect([x, y, z].map((it) => Math.round(it) + 0)).toEqual([0, 0, -1]);
  });
});
