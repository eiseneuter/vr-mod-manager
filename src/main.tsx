import React from "react";
import ReactDOM from "react-dom/client";
import "./App.css";
import App from "./App";

// Standardmäßiges Browser-Kontextmenü (Rechtsklick / RMT) vollständig deaktivieren
document.addEventListener("contextmenu", (e) => {
  e.preventDefault();
});

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
