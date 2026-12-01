import React from "react";
import ReactDOM from "react-dom/client";

import TrayApp from "./TrayApp";
import "./styles/tray.css";
import "./styles/tray-app.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <TrayApp />
  </React.StrictMode>,
);
