import { LOGGER_CONFIG } from "@xrf/logging";

/**
 * Turns off all logging in tests; a test that checks log output turns it back on.
 */
export function mockLogger(): void {
  LOGGER_CONFIG.setEnabled(false);
}
