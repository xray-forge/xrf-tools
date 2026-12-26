import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";
import { Component, ComponentType, ErrorInfo, ReactNode } from "react";

export interface IErrorBoundaryFallbackProps {
  error: Error;
  /** Renders the subtree again, without reloading the window. */
  onRetry: () => void;
}

export interface IErrorBoundaryProps {
  children: ReactNode;
  fallback: ComponentType<IErrorBoundaryFallbackProps>;
  /** Key that clears a caught error when it changes, such as the current route; without it only a retry does. */
  resetKey?: string;
  /** Called with a caught error and its component stack. */
  onCaught?: (error: Error, componentStack: Nullable<string>) => void;
}

interface IErrorBoundaryState {
  error: Nullable<Error>;
}

/**
 * Error boundary that shows a fallback when the subtree below it fails to render.
 */
export class ErrorBoundary extends Component<IErrorBoundaryProps, IErrorBoundaryState> {
  public static getDerivedStateFromError(error: Error): IErrorBoundaryState {
    return { error };
  }

  private readonly log: Logger = new Logger("ErrorBoundary");

  public constructor(props: IErrorBoundaryProps) {
    super(props);

    this.state = { error: null };
  }

  public componentDidCatch(error: Error, info: ErrorInfo): void {
    // Only the component stack says where the render failed.
    this.log.error("Render failed:", error, info.componentStack);

    this.props.onCaught?.(error, info.componentStack ?? null);
  }

  public componentDidUpdate(previous: IErrorBoundaryProps): void {
    if (this.state.error && previous.resetKey !== this.props.resetKey) {
      this.setState({ error: null });
    }
  }

  public render(): ReactNode {
    const { error } = this.state;

    if (error) {
      const Fallback: ComponentType<IErrorBoundaryFallbackProps> = this.props.fallback;

      return <Fallback error={error} onRetry={() => this.setState({ error: null })} />;
    } else {
      return this.props.children;
    }
  }
}
