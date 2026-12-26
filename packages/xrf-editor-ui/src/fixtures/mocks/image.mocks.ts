import { Nullable } from "@xrf/types";

/**
 * Replaces `Image` with one that loads as soon as its `src` is set, since jsdom never loads images.
 *
 * Its size is the one passed to the constructor.
 */
export function mockImageLoading(): void {
  global.Image = class {
    public onload: Nullable<() => void> = null;
    public onerror: Nullable<() => void> = null;

    private source: string = "";

    public constructor(
      public width: number = 0,
      public height: number = 0
    ) {}

    public get src(): string {
      return this.source;
    }

    public set src(value: string) {
      this.source = value;
      queueMicrotask(() => this.onload?.());
    }
  } as unknown as typeof Image;
}
