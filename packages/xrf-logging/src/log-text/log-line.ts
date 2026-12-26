/**
 * Text of one logged line, cut at a maximum length and then ended with a marker.
 */
export class LogLine {
  private readonly maxLength: number;

  /** Text written so far, in order, never longer than the maximum length in all. */
  private readonly chunks: Array<string> = [];

  /** Number of characters the chunks hold. */
  private written: number = 0;

  /** Whether text was cut, after which nothing more is kept. */
  private cut: boolean = false;

  /**
   * @param maxLength - Number of characters the line keeps.
   */
  public constructor(maxLength: number) {
    this.maxLength = maxLength;
  }

  /**
   * Returns whether text was cut, after which writing more is wasted work.
   */
  public get isCut(): boolean {
    return this.cut;
  }

  /**
   * Returns the number of characters the line can still take.
   */
  public get room(): number {
    return Math.max(this.maxLength - this.written, 0);
  }

  /**
   * Adds text to the line, cutting what does not fit.
   *
   * @param text - Next piece of the line.
   */
  public emit(text: string): void {
    const room: number = this.room;

    if (text.length > room) {
      this.chunks.push(text.slice(0, room));
      this.written = this.maxLength;
      this.cut = true;
    } else {
      this.chunks.push(text);
      this.written += text.length;
    }
  }

  /**
   * Runs a write, replacing its partial output with a fallback when it throws.
   *
   * @param write - Writes one value into this line.
   * @param fallback - Text written when it throws.
   */
  public emitOrFallBack(write: () => void, fallback: string): void {
    const chunkCount: number = this.chunks.length;
    const written: number = this.written;
    const isCut: boolean = this.cut;

    try {
      write();
    } catch {
      this.chunks.length = chunkCount;
      this.written = written;
      this.cut = isCut;
      this.emit(fallback);
    }
  }

  /**
   * Returns the line's text, ending with a marker when anything was cut.
   */
  public toText(): string {
    const text: string = this.chunks.join("");

    return this.cut ? `${text}… [cut at ${this.maxLength} characters]` : text;
  }
}
