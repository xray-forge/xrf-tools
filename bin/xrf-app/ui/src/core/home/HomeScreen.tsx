import { Container, ContainerConfig } from "@wirestate/core";
import { ContainerProvider, useContainer } from "@wirestate/react";
import { ReactElement, useMemo } from "react";

import { HomeKeybindsService } from "@/core/home/services/home-keybinds.service";

import { HomeScreenContent, IHomeScreenProps } from "./HomeScreenContent";

/**
 * The searchable home surface for launching tools.
 */
export function HomeScreen(props: IHomeScreenProps): ReactElement {
  const parent: Container = useContainer();
  const config: ContainerConfig = useMemo(() => ({ bindings: [HomeKeybindsService], parent }), [parent]);

  return (
    <ContainerProvider config={config}>
      <HomeScreenContent {...props} />
    </ContainerProvider>
  );
}
