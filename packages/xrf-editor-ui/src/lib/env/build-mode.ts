/**
 * Returns whether this is a development build.
 */
export function isDevelopmentBuild(): boolean {
  return process.env.NODE_ENV !== "production";
}
