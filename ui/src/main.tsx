import React from "react";
import ReactDOM from "react-dom/client";
import "./index.css";
import "./i18n";
import App from "./App";
import { AppProvider } from "./state";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { VaultGate } from "./components/Vault";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ErrorBoundary>
      <VaultGate>
        <AppProvider>
          <App />
        </AppProvider>
      </VaultGate>
    </ErrorBoundary>
  </React.StrictMode>,
);
