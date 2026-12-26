/**
 * Returns whether the webview runs on macOS or another Apple system.
 *
 * `navigator.platform` is deprecated, but it is the only synchronous source; `userAgentData` exists only in Chromium.
 * The user agent is the fallback when the platform is empty, as in tests.
 */
export function isApplePlatform(): boolean {
  return typeof navigator !== "undefined" && /mac|iphone|ipad/i.test(navigator.platform || navigator.userAgent);
}
