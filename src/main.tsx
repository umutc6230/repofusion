import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";
import { applyLang, applyTheme, loadLangPref, loadThemePref } from "./prefs";

// Ilk boyamadan once: yanlis dil/tema ile parlama olmasin.
applyLang(loadLangPref());
applyTheme(loadThemePref());

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
