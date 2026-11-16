// Shows what went wrong, with a way out, instead of a blank window.
import * as React from "react";
import i18n from "@/i18n";

export class ErrorBoundary extends React.Component<{ children: React.ReactNode }, { error: Error | null }> {
  state = { error: null as Error | null };

  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  render() {
    if (!this.state.error) return this.props.children;
    return (
      <div className="flex h-full items-center justify-center p-8">
        <div className="max-w-xl space-y-3 rounded-xl border bg-card p-6 text-card-foreground shadow-sm">
          <h1 className="text-lg font-semibold">{i18n.t("crash.title")}</h1>
          <p className="text-sm text-muted-foreground">{i18n.t("crash.body")}</p>
          <pre className="max-h-40 overflow-auto rounded bg-muted p-2 text-xs">{String(this.state.error)}</pre>
          <button
            className="rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground"
            onClick={() => window.location.reload()}
          >
            {i18n.t("crash.reload")}
          </button>
        </div>
      </div>
    );
  }
}
