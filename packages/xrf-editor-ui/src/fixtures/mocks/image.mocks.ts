import { Nullable } from "@xrf/types";

/**
 * Loads every image as soon as it is given a source, which jsdom never does: a decode waiting for one would hang. The
 * url stays visible as `src`.
 */
export function mockImageLoading(): void {
  global.Image = class {
    public onload: Nullable<() => void> = null;
    public onerror: Nullable<() => void> = null;

    private source: string = "";

    public get src(): string {
      return this.source;
    }

    public set src(value: string) {
      this.source = value;
      queueMicrotask(() => this.onload?.());
    }
  } as unknown as typeof Image;
}
