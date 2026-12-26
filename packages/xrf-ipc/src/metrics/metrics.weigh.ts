import { Nullable, Optional } from "@xrf/types";

/**
 * Encoder shared by all calls, since creating one per call costs more than the measurement.
 */
const ENCODER: TextEncoder = new TextEncoder();

/**
 * Returns the size of a payload as JSON.
 *
 * @param value - Payload to weigh.
 * @returns Size in bytes, zero for an absent payload, or null when it cannot be serialized.
 */
export function weighIpcPayload(value: unknown): Nullable<number> {
  try {
    const json: Optional<string> = JSON.stringify(value);

    return json === undefined ? 0 : ENCODER.encode(json).length;
  } catch (error: unknown) {
    // A failed measurement must not fail the command. It is reported to the console, since the UI log sends `Logger`
    // lines through a weighed command, which would warn again.
    console.warn("Cannot weigh IPC payload:", error);

    return null;
  }
}
