import { Component, type ErrorInfo, type ReactNode } from "react";

interface Props { children: ReactNode }
interface State { failed: boolean }

export class ErrorBoundary extends Component<Props, State> {
  state: State = { failed: false };

  static getDerivedStateFromError(): State {
    return { failed: true };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error("Story Current presentation failed", error, info.componentStack);
  }

  render() {
    if (this.state.failed) {
      return <main className="loading" role="alert"><h1>Story Current paused safely.</h1><p>The presentation failed. Reload to restore the last Rust-validated receipt.</p></main>;
    }
    return this.props.children;
  }
}
