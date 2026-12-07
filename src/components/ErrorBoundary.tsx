import { Component, type ErrorInfo, type ReactNode } from "react";

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  hasError: boolean;
  detail: string | null;
}

export class ErrorBoundary extends Component<
  ErrorBoundaryProps,
  ErrorBoundaryState
> {
  public state: ErrorBoundaryState = {
    hasError: false,
    detail: null,
  };

  public static getDerivedStateFromError(error: unknown): ErrorBoundaryState {
    return {
      hasError: true,
      detail: error instanceof Error ? error.message : "Error desconocido",
    };
  }

  public componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error("Error de interfaz:", error, info.componentStack);
  }

  public render(): ReactNode {
    if (this.state.hasError) {
      return (
        <div className="fatal-screen">
          <div className="fatal-card">
            <span className="eyebrow">Error de interfaz</span>
            <h1>La vista se detuvo</h1>
            <p>
              Se produjo un error no controlado en React. Los datos de SQLite no
              se han modificado.
            </p>
            <code>{this.state.detail}</code>
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => window.location.reload()}
            >
              Recargar interfaz
            </button>
          </div>
        </div>
      );
    }

    return this.props.children;
  }
}
