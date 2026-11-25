import React from "react";
import ReactDOM from "react-dom/client";
import "./index.css";
import "./i18n";
import App from "./App";
import { AppProvider } from "./state";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { VaultGate } from "./components/Vault";
import { TipProvider } from "./components/ui";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ErrorBoundary>
      <TipProvider>
        <VaultGate>
          <AppProvider>
            <App />
          </AppProvider>
        </VaultGate>
      </TipProvider>
    </ErrorBoundary>
  </React.StrictMode>,
);
