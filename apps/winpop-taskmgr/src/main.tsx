import React from "react";
import ReactDOM from "react-dom/client";
import "./icons.css";
import ErrorBoundary from "./components/ErrorBoundary";
import { bootstrapInitialAppearance } from "./lib/theme";
import "./index.css";
import App from "./App";

bootstrapInitialAppearance();

const root = document.getElementById("root");
if (root) {
  ReactDOM.createRoot(root).render(
    <React.StrictMode>
      <ErrorBoundary label="application">
        <App />
      </ErrorBoundary>
    </React.StrictMode>,
  );
}
