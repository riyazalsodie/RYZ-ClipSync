import { useEffect, useRef, useState } from "react";

import { api, onAutoStartupChanged, onMonitoringChanged, onTrayClipboardUpdated } from "./api";
import type { ClipItem } from "./types";
import { imageSource } from "./utils";

function ClipboardGlyph() {
  return (
    <svg viewBox="0 0 24 24">
      <path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2" />
      <rect x="8" y="2" width="8" height="4" rx="1" />
    </svg>
  );
}

function CopyGlyph() {
  return (
    <svg viewBox="0 0 24 24">
      <rect x="9" y="9" width="13" height="13" rx="2" />
      <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
    </svg>
  );
}

function TrashGlyph() {
  return (
    <svg viewBox="0 0 24 24">
      <polyline points="3 6 5 6 21 6" />
      <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
      <line x1="10" y1="11" x2="10" y2="17" />
      <line x1="14" y1="11" x2="14" y2="17" />
    </svg>
  );
}

function RotateGlyph() {
  return (
    <svg viewBox="0 0 24 24">
      <path d="M21 12a9 9 0 1 1-2.64-6.36" />
      <polyline points="21 3 21 9 15 9" />
    </svg>
  );
}

function QuitGlyph() {
  return (
    <svg viewBox="0 0 24 24">
      <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" />
      <polyline points="16 17 21 12 16 7" />
      <line x1="21" y1="12" x2="9" y2="12" />
    </svg>
  );
}

export default function TrayApp() {
  const [history, setHistory] = useState<ClipItem[]>([]);
  const [monitoring, setMonitoring] = useState(true);
  const [autoStartup, setAutoStartup] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let cancelled = false;

    (async () => {
      const [items, startup, monitor] = await Promise.all([
        api.getRecentItems(5).catch(() => [] as ClipItem[]),
        api.getAutoStartup().catch(() => false),
        api.getMonitoringStatus().catch(() => true),
      ]);
      if (cancelled) return;
      setHistory(items);
      setAutoStartup(startup);
      setMonitoring(monitor);
    })();

    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    const unlisteners: Array<() => void> = [];
    let disposed = false;
    const keep = (promise: Promise<() => void>) => {
      promise.then((unlisten) => {
        if (disposed) unlisten();
        else unlisteners.push(unlisten);
      });
    };

    keep(onTrayClipboardUpdated((items) => setHistory(items)));
    keep(onMonitoringChanged((enabled) => setMonitoring(enabled)));
    keep(onAutoStartupChanged((enabled) => setAutoStartup(enabled)));

    return () => {
      disposed = true;
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    const element = containerRef.current;
    if (!element) return;
    const measure = () => {
      void api.resizeTray(element.offsetHeight);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    // Fonts can change the row heights after the first measurement.
    if (document.fonts?.ready) {
      void document.fonts.ready.then(measure);
    }
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const handler = (event: MouseEvent) => {
      if (event.target === document.body) void api.closeWindow();
    };
    document.body.addEventListener("click", handler);
    return () => document.body.removeEventListener("click", handler);
  }, []);

  async function copyAndClose(item: ClipItem) {
    if (item.type === "image") {
      await api.copyImage(imageSource(item)).catch(() => false);
    } else {
      await api.copyText(item.text ?? "").catch(() => false);
    }
    void api.closeWindow();
  }

  async function openMain() {
    void api.closeWindow();
    await api.trayAction("open-main");
  }

  return (
    <div
      className="tray-root"
      onClick={(event) => {
        if (event.target === event.currentTarget) void api.closeWindow();
      }}
    >
      <div className="tray-container" ref={containerRef}>
        <div className="menu-item action-open" onClick={openMain}>
          <span className="icon">
            <ClipboardGlyph />
          </span>
          <span className="label">Open RYZ ClipSync</span>
          <span className="shortcut">Ctrl+Shift+V</span>
        </div>
        <div
          className="menu-item action-copy-latest"
          onClick={() => {
            if (history.length > 0) void copyAndClose(history[0]);
            else void api.closeWindow();
          }}
        >
          <span className="icon">
            <CopyGlyph />
          </span>
          <span className="label">Copy Latest Item</span>
        </div>

        <div className="divider" />

        <div className="section-title">RECENT CLIPS</div>
        <div id="recent-items-list">
          {history.slice(0, 5).map((item, index) => {
            const preview =
              item.type === "image"
                ? `Image${item.width && item.height ? ` (${item.width}×${item.height})` : ""}`
                : (item.text ?? "").length > 35
                  ? `${(item.text ?? "").substring(0, 35).replace(/\n/g, " ")}...`
                  : (item.text ?? "").replace(/\n/g, " ");
            return (
              <div
                className="recent-item"
                key={`${item.id ?? item.timestamp}-${index}`}
                onClick={() => void copyAndClose(item)}
              >
                {index + 1}. {preview}
              </div>
            );
          })}
          {history.length === 0 ? (
            <div
              className="recent-item"
              style={{ opacity: 0.5, pointerEvents: "none" }}
            >
              No items
            </div>
          ) : null}
        </div>

        <div className="divider" />

        <div
          className="menu-item action-toggle-monitoring"
          onClick={() => void api.trayAction("toggle-monitoring")}
        >
          <span className={`icon${monitoring ? "" : " resumed"}`} id="monitoring-icon">
            <svg className="ic-pause" viewBox="0 0 24 24">
              <rect x="6" y="5" width="4" height="14" rx="1" />
              <rect x="14" y="5" width="4" height="14" rx="1" />
            </svg>
            <svg className="ic-play" viewBox="0 0 24 24">
              <path d="M7 4.5v15a1 1 0 0 0 1.53.85l12-7.5a1 1 0 0 0 0-1.7l-12-7.5A1 1 0 0 0 7 4.5z" />
            </svg>
          </span>
          <span className="label" id="monitoring-text">
            {monitoring ? "Pause Monitoring" : "Resume Monitoring"}
          </span>
        </div>
        <div
          className="menu-item action-clear-history danger"
          onClick={() => {
            void api.deleteAll().then(() => api.closeWindow());
          }}
        >
          <span className="icon">
            <TrashGlyph />
          </span>
          <span className="label">Clear All History</span>
        </div>
        <div
          className="menu-item action-toggle-startup"
          onClick={() => {
            const enabled = !autoStartup;
            setAutoStartup(enabled);
            void api.setAutoStartup(enabled).catch(() => setAutoStartup(!enabled));
          }}
        >
          <span className="icon">
            <RotateGlyph />
          </span>
          <span className="label">Auto Startup</span>
          <input
            type="checkbox"
            id="startup-checkbox"
            checked={autoStartup}
            onChange={(event) => {
              const enabled = event.target.checked;
              setAutoStartup(enabled);
              void api.setAutoStartup(enabled).catch(() => setAutoStartup(!enabled));
            }}
            onClick={(event) => event.stopPropagation()}
          />
        </div>

        <div className="divider" />

        <div className="menu-item action-quit" onClick={() => void api.trayAction("quit")}>
          <span className="icon">
            <QuitGlyph />
          </span>
          <span className="label">Quit RYZ ClipSync</span>
        </div>
      </div>
    </div>
  );
}
