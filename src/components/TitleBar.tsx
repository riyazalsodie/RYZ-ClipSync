import { useEffect, useRef, useState } from "react";

import { CloseIcon, GearIcon, MinusIcon, PinIcon } from "./icons";

interface TitleBarProps {
  settingsOpen: boolean;
  alwaysOnTop: boolean;
  onToggleSettings: () => void;
  onTogglePin: () => void;
  onMinimize: () => void;
  onClose: () => void;
}

export function TitleBar({
  settingsOpen,
  alwaysOnTop,
  onToggleSettings,
  onTogglePin,
  onMinimize,
  onClose,
}: TitleBarProps) {
  const [spin, setSpin] = useState<"" | "spin-in" | "spin-out">("");
  const firstRender = useRef(true);

  useEffect(() => {
    if (firstRender.current) {
      firstRender.current = false;
      return;
    }
    setSpin(settingsOpen ? "spin-in" : "spin-out");
  }, [settingsOpen]);

  return (
    <div className="title-bar" data-tauri-drag-region>
      <div className="title" data-tauri-drag-region>
        <div className="title-icon">
          <img id="titleLogo" src="/logo.png" alt="RYZ ClipSync" />
        </div>
        RYZ ClipSync
      </div>
      <div className="window-controls">
        <button
          className={`win-dot dot-settings${settingsOpen ? " open" : ""}${spin ? ` ${spin}` : ""}`}
          id="settingsBtn"
          title="Settings"
          aria-label="Open settings"
          aria-expanded={settingsOpen}
          onClick={onToggleSettings}
          onAnimationEnd={() => setSpin("")}
        >
          <GearIcon />
        </button>
        <button
          className={`win-dot dot-pin${alwaysOnTop ? " active" : ""}`}
          id="pinBtn"
          title="Always on Top"
          aria-label="Toggle always on top"
          aria-pressed={alwaysOnTop}
          onClick={onTogglePin}
        >
          <PinIcon />
        </button>
        <button
          className="win-dot dot-minimize"
          id="minimizeBtn"
          title="Minimize"
          onClick={onMinimize}
        >
          <MinusIcon />
        </button>
        <button
          className="win-dot dot-close"
          id="closeBtn"
          title="Close to Tray"
          onClick={onClose}
        >
          <CloseIcon />
        </button>
      </div>
    </div>
  );
}
