import { ContainerConfig } from "@wirestate/core";

/**
 * Container configuration without a parent, which the owning scope supplies.
 */
export type IContainerDefinition = Omit<ContainerConfig, "parent">;
