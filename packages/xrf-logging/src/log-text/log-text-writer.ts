import { Nullable } from "@xrf/types";

import { LogLine } from "#/log-text/log-line";
import { ILogValuePlace } from "#/log-text/log-text-writer.types";

/**
 * Writes the values of a logged line as one text, joined by spaces as the console shows them.
 *
 * - A top-level string is kept as it is, and a top-level `Error` is written as its stack.
 * - Any other value is written as JSON, down to {@link LogTextWriter.MAX_DEPTH}. Deeper containers become `[Object]` or
 *   `[Array]`, and a reference back to an enclosing container becomes `[Circular]`.
 * - A nested `Error` is written as its name and message, and a `Map` or `Set` as its size and items.
 * - A value JSON has no form for, such as `undefined`, a BigInt, a function, a DOM node or a buffer, becomes a readable
 *   marker.
 *
 * No value makes it throw: one that cannot be read, such as a throwing getter, becomes `[Unreadable]`. Walking stops
 * once the line is cut, so a huge value costs no more than the text shown.
 */
export class LogTextWriter {
  /** Number of characters a line's text keeps before it is cut and marked as cut. */
  public static readonly MAX_LENGTH: number = 8_192;

  /** Depth of nested objects and arrays written before a marker replaces the rest. */
  public static readonly MAX_DEPTH: number = 5;

  private static readonly UNREADABLE: string = "[Unreadable]";

  /**
   * Writes the values of one line.
   *
   * @param args - Values the line was logged with.
   * @param maxLength - Number of characters kept; longer text is cut and ends with a marker.
   * @returns The line's text.
   */
  public static write(args: ReadonlyArray<unknown>, maxLength: number = LogTextWriter.MAX_LENGTH): string {
    // A getter or `toJSON` that logs re-enters here, so each line needs its own writer.
    const writer: LogTextWriter = new LogTextWriter(new LogLine(maxLength));

    writer.writeLine(args);

    return writer.line.toText();
  }

  /**
   * Formats an error as its stack, with its name and message added when the stack lacks the message.
   *
   * @param error - Error to write.
   * @returns The stack, or the name and message when there is none.
   */
  private static formatError(error: Error): string {
    const head: string = Error.prototype.toString.call(error);
    const stack: unknown = error.stack;

    if (typeof stack !== "string" || stack.length === 0) {
      return head;
    }

    return stack.includes(error.message) ? stack : `${head}\n${stack}`;
  }

  /**
   * Returns the marker for an object not worth walking.
   *
   * @param value - Object inside the line.
   * @returns The marker, or null for a container to walk.
   */
  private static markerOf(value: object): Nullable<string> {
    if (value instanceof Error) {
      return JSON.stringify(Error.prototype.toString.call(value));
    } else if (value instanceof Date) {
      return Number.isNaN(value.getTime()) ? "Invalid Date" : JSON.stringify(value.toISOString());
    } else if (typeof Node === "function" && value instanceof Node) {
      return `[${value.nodeName}]`;
    } else if (typeof Window === "function" && value instanceof Window) {
      return "[Window]";
    } else if (ArrayBuffer.isView(value)) {
      return `${value.constructor.name}(${value.byteLength} bytes)`;
    } else if (value instanceof ArrayBuffer) {
      return `ArrayBuffer(${value.byteLength} bytes)`;
    }

    return null;
  }

  /**
   * Returns whether the object defines `toJSON`, which `JSON.stringify` would call.
   *
   * @param value - Object inside the line.
   */
  private static hasToJson(value: object): value is { toJSON: () => unknown } {
    return typeof (value as { toJSON?: unknown }).toJSON === "function";
  }

  private readonly line: LogLine;

  private constructor(line: LogLine) {
    this.line = line;
  }

  /**
   * Writes the values, separated by spaces, until the line is cut.
   *
   * @param args - Values the line was logged with.
   */
  private writeLine(args: ReadonlyArray<unknown>): void {
    for (let index: number = 0; index < args.length && !this.line.isCut; index += 1) {
      if (index > 0) {
        this.line.emit(" ");
      }

      this.writeTopValue(args[index]);
    }
  }

  /**
   * Writes a top-level value: a string or an error as text, anything else as JSON.
   *
   * @param value - Value to write.
   */
  private writeTopValue(value: unknown): void {
    this.line.emitOrFallBack(() => {
      if (typeof value === "string") {
        this.writeString(value, false);
      } else if (value instanceof Error) {
        this.line.emit(LogTextWriter.formatError(value));
      } else {
        this.writeValue(value, { depth: 0, ancestors: [] });
      }
    }, LogTextWriter.UNREADABLE);
  }

  /**
   * Writes a string, copying no more of it than the line has room for.
   *
   * @param text - Raw string.
   * @param isQuoted - Whether it is written as a JSON string, as inside a value.
   */
  private writeString(text: string, isQuoted: boolean): void {
    // One character past the room is enough to mark the cut, since quoting and escaping only lengthen the text.
    const kept: string = text.slice(0, this.line.room + 1);

    this.line.emit(isQuoted ? JSON.stringify(kept) : kept);
  }

  /**
   * Writes a value inside the line as JSON, or as a marker when JSON has no form for it.
   *
   * @param value - Value at any depth.
   * @param place - Position of the value.
   */
  private writeValue(value: unknown, place: ILogValuePlace): void {
    switch (typeof value) {
      case "string":
        return this.writeString(value, true);
      case "number":
      case "boolean":
        return this.line.emit(String(value));
      case "bigint":
        return this.line.emit(`${value}n`);
      case "undefined":
        return this.line.emit("undefined");
      case "symbol":
        return this.line.emit(value.toString());
      case "function":
        return this.line.emit(value.name ? `[Function ${value.name}]` : "[Function]");
      case "object":
        if (value === null) {
          return this.line.emit("null");
        }

        // A proxy can throw from any trap, and one unreadable object must not lose the rest of the line.
        return this.line.emitOrFallBack(() => this.writeObject(value, place), LogTextWriter.UNREADABLE);
    }
  }

  /**
   * Writes an object as a marker when it is circular, too deep or not worth walking, and otherwise walks it.
   *
   * @param value - Object to write.
   * @param place - Position of the object.
   */
  private writeObject(value: object, place: ILogValuePlace): void {
    if (place.ancestors.includes(value)) {
      return this.line.emit("[Circular]");
    }

    const marker: Nullable<string> = LogTextWriter.markerOf(value);

    if (marker !== null) {
      return this.line.emit(marker);
    } else if (place.depth >= LogTextWriter.MAX_DEPTH) {
      return this.line.emit(Array.isArray(value) ? "[Array]" : "[Object]");
    }

    const inside: ILogValuePlace = { depth: place.depth + 1, ancestors: [...place.ancestors, value] };

    if (value instanceof Map) {
      this.line.emit(`Map(${value.size}) `);
      this.writeItems(value.entries(), inside);
    } else if (value instanceof Set) {
      this.line.emit(`Set(${value.size}) `);
      this.writeItems(value.values(), inside);
    } else if (Array.isArray(value)) {
      this.writeArray(value, inside);
    } else if (LogTextWriter.hasToJson(value)) {
      // One level deeper, so a `toJSON` that returns an object with its own `toJSON` still ends.
      this.writeValue(value.toJSON(), inside);
    } else {
      this.writeRecord(value as Record<string, unknown>, inside);
    }
  }

  /**
   * Writes the items of an iterator as a JSON array, taking none once the line is cut.
   *
   * @param items - A map's entries, each written as a key and value pair, or a set's values.
   * @param place - Position of each item.
   */
  private writeItems(items: Iterator<unknown>, place: ILogValuePlace): void {
    this.line.emit("[");

    for (let index: number = 0; !this.line.isCut; index += 1) {
      const item: IteratorResult<unknown> = items.next();

      if (item.done) {
        break;
      } else if (index > 0) {
        this.line.emit(",");
      }

      this.writeValue(item.value, place);
    }

    this.line.emit("]");
  }

  /**
   * Writes an array as JSON.
   *
   * @param value - Array to write.
   * @param place - Position of each element.
   */
  private writeArray(value: ReadonlyArray<unknown>, place: ILogValuePlace): void {
    const count: number = value.length;

    this.line.emit("[");

    for (let index: number = 0; index < count && !this.line.isCut; index += 1) {
      if (index > 0) {
        this.line.emit(",");
      }

      this.writeProperty(value as unknown as Record<string, unknown>, String(index), place);
    }

    this.line.emit("]");
  }

  /**
   * Writes an object's own enumerable properties as JSON.
   *
   * @param value - Object to write.
   * @param place - Position of each property's value.
   */
  private writeRecord(value: Record<string, unknown>, place: ILogValuePlace): void {
    const keys: ReadonlyArray<string> = Object.keys(value);

    this.line.emit("{");

    for (let index: number = 0; index < keys.length && !this.line.isCut; index += 1) {
      if (index > 0) {
        this.line.emit(",");
      }

      this.line.emit(`${JSON.stringify(keys[index])}:`);
      this.writeProperty(value, keys[index], place);
    }

    this.line.emit("}");
  }

  /**
   * Writes a property's value as JSON, or the unreadable marker when its getter throws.
   *
   * @param owner - Object or array holding the property.
   * @param key - Property name or array index.
   * @param place - Position of the property's value.
   */
  private writeProperty(owner: Record<string, unknown>, key: string, place: ILogValuePlace): void {
    let item: unknown;

    try {
      item = owner[key];
    } catch {
      return this.line.emit(LogTextWriter.UNREADABLE);
    }

    this.writeValue(item, place);
  }
}
