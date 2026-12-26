export interface ILogger {
  log(...args: Array<unknown>): void;
  info(...args: Array<unknown>): void;
  debug(...args: Array<unknown>): void;
  error(...args: Array<unknown>): void;
  warn(...args: Array<unknown>): void;
}

/**
 * Severity of a logged line, most severe first.
 */
export enum ELogLevel {
  ERROR = "error",
  WARN = "warn",
  INFO = "info",
  DEBUG = "debug",
}

/**
 * Destination of logged lines besides the console.
 */
export interface ILogSink {
  /**
   * Takes one logged line. It runs inside the logging call, so it must be cheap and must not throw or log.
   *
   * @param level - Severity of the line.
   * @param scope - Prefix of the logger that wrote it.
   * @param args - Values of the line, not yet serialized.
   */
  write(level: ELogLevel, scope: string, args: ReadonlyArray<unknown>): void;
}
