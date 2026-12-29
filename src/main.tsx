import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { FloatingBarApp } from "./components/FloatingBarApp";
import { ToastOverlayApp } from "./components/ToastOverlayApp";
import { SettingsApp } from "./components/SettingsApp";
import "./styles.css";

const label = getCurrentWindow().label;

function Root() {
  if (label === "toast") return <ToastOverlayApp />;
  if (label === "settings") return <SettingsApp />;
  return <FloatingBarApp />;
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>
);
