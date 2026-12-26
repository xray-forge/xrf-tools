import { dirname } from "node:path";

/**
 * Turns the windowing of `@mui/x-virtualizer` on or off; by default it is off under a test runner.
 *
 * The virtualizer reads the flag once, when it creates its store, so call this before rendering. The flag's module is
 * resolved from the virtualizer's own location, so it is the same instance.
 *
 * @param isEnabled - Whether the virtualizer renders only visible rows, as in a browser.
 */
export function setVirtualizationEnabled(isEnabled: boolean): void {
  const path: string = require.resolve("@base-ui/utils/platform", {
    paths: [dirname(require.resolve("@mui/x-virtualizer"))],
  });
  const { platform }: { platform: { env: { jsdom: boolean } } } = require(path);

  platform.env.jsdom = !isEnabled;
}
