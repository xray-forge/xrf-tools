import { AnyCallable } from "@xrf/types";

import { LOGGER_CONFIG } from "#/logger-config";
import { PREFIX_TIMESTAMP_TAG } from "#/logger-prefix";
import { ELogLevel, ILogger } from "#/logger.types";

/**
 * Console methods as they are when this module loads.
 *
 * A devtools hook, such as React DevTools', replaces them later, and devtools would then link every line to the hook.
 */
const CONSOLE = {
  log: console.log,
  info: console.info,
  warn: console.warn,
  error: console.error,
  debug: console.debug,
} as const;

/**
 * Method of a disabled logger, which does nothing.
 */
function noop(): void {}

/**
 * Writes lines to the console under a styled prefix, and to the sink of {@link LOGGER_CONFIG}.
 *
 * The settings are read at each line. Each method wraps the console's, so devtools links a line to its caller only when
 * the page's source maps list this package as ignored.
 */
export class Logger implements ILogger {
  public static readonly PREFIX_STYLE: string = "color: #bada53; font-weight: 700;";

  /** Logger behind the static methods. The class creates it while initialising, so the prefix style must stay above. */
  protected static global: Logger = new Logger("application");

  /** Logs a general message, which the sink receives as informational. */
  public static readonly log: AnyCallable = this.global.log;

  /** Logs an informational message. */
  public static readonly info: AnyCallable = this.global.info;

  /** Logs a warning message. */
  public static readonly warn: AnyCallable = this.global.warn;

  /** Logs an error message. */
  public static readonly error: AnyCallable = this.global.error;

  /** Logs a debug message. */
  public static readonly debug: AnyCallable = this.global.debug;

  public static getLogTagsForPrefix(prefix: string): Array<unknown> {
    return [`%c %s [${prefix}]`, Logger.PREFIX_STYLE, PREFIX_TIMESTAMP_TAG];
  }

  public readonly prefix: string;
  public readonly isEnabled: boolean;

  /**
   * Creates a logger, which writes only while {@link LOGGER_CONFIG} has logging on.
   *
   * @param prefix - Console tag, and the scope the sink receives.
   * @param isEnabled - Whether this logger writes anything.
   */
  public constructor(prefix: string, isEnabled: boolean = true) {
    this.prefix = prefix;
    this.isEnabled = isEnabled;
    this.log = this.createMethod("log", ELogLevel.INFO);
    this.info = this.createMethod("info", ELogLevel.INFO);
    this.warn = this.createMethod("warn", ELogLevel.WARN);
    this.error = this.createMethod("error", ELogLevel.ERROR);
    this.debug = this.createMethod("debug", ELogLevel.DEBUG);
  }

  /** Logs a general message, which the sink receives as informational. */
  public readonly log: AnyCallable;

  /** Logs an informational message. */
  public readonly info: AnyCallable;

  /** Logs a warning message. */
  public readonly warn: AnyCallable;

  /** Logs an error message. */
  public readonly error: AnyCallable;

  /** Logs a debug message. */
  public readonly debug: AnyCallable;

  /**
   * Sends a line to the sink alone, for one the console already shows, such as an uncaught failure.
   *
   * @param level - Severity of the line.
   * @param args - Values of the line.
   */
  public record(level: ELogLevel, ...args: Array<unknown>): void {
    if (this.isEnabled && LOGGER_CONFIG.isEnabled) {
      LOGGER_CONFIG.sink?.write(level, this.prefix, args);
    }
  }

  /**
   * Creates a method that prints a line under the prefix, then sends it to the sink.
   *
   * A disabled logger gets the shared no-op.
   *
   * @param method - Console method that prints the line.
   * @param level - Severity the sink receives.
   */
  private createMethod(method: keyof typeof CONSOLE, level: ELogLevel): AnyCallable {
    if (!this.isEnabled) {
      return noop;
    }

    const prefix: string = this.prefix;
    const print: AnyCallable = CONSOLE[method].bind(console, ...Logger.getLogTagsForPrefix(prefix));

    return (...args: Array<unknown>): void => {
      if (!LOGGER_CONFIG.isEnabled) {
        return;
      }

      print(...args);
      LOGGER_CONFIG.sink?.write(level, prefix, args);
    };
  }
}
