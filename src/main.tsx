import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App";
import { TrayView } from "./components/TrayView";
import "./styles/tokens.css";
import "./styles/app.css";
import "./styles/tray.css";

const isTray = getCurrentWindow().label === "tray";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>{isTray ? <TrayView /> : <App />}</React.StrictMode>,
);
