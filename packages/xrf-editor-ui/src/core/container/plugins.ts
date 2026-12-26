import { CommandsPlugin, EventsPlugin, QueriesPlugin, WirestatePlugin } from "@wirestate/core";
import { DevToolsPlugin } from "@wirestate/core/devtools";
import { ObservablePlugin } from "@wirestate/mobx";
import { FlowCancellationPlugin } from "@xrf/flow";

import { KeybindCommandBindingPlugin } from "@/core/commands";

/**
 * Creates the plugins every container runs with, in the application and in tests.
 *
 * @param withDevtoolsPlugin - Whether to add the devtools plugin.
 */
export function createContainerPlugins(withDevtoolsPlugin: boolean = false): Array<WirestatePlugin> {
  return [
    new CommandsPlugin(),
    new EventsPlugin(),
    new FlowCancellationPlugin(),
    new KeybindCommandBindingPlugin(),
    new ObservablePlugin(),
    new QueriesPlugin(),
    ...(withDevtoolsPlugin ? [new DevToolsPlugin()] : []),
  ];
}
