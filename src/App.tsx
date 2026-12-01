import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { MouseEvent } from "react";

import {
  api,
  onAutoStartupChanged,
  onClipboardUpdated,
  onMonitoringChanged,
  onShowToast,
} from "./api";
import type { AppSettings, ClipItem, ImportResult, SelectBackupResult } from "./types";
import { DEFAULT_SETTINGS } from "./types";
import { imageSource, isHttpUrl } from "./utils";

import { ClipList } from "./components/ClipList";
import { ConfirmModal } from "./components/ConfirmModal";
import { ContextMenu, type ContextAction } from "./components/ContextMenu";
import { ExportModal } from "./components/ExportModal";
import { ImportModal } from "./components/ImportModal";
import { Onboarding } from "./components/Onboarding";
import { Pagination } from "./components/Pagination";
import { SettingsPanel } from "./components/SettingsPanel";
import { TitleBar } from "./components/TitleBar";
import { Toast } from "./components/Toast";
import { PinTabIcon, SearchIcon, TrashIcon } from "./components/icons";

const PAGE_SIZE = 50;
const OB_KEY = "ryz-clipsync-onboarded";
const OB_DEMO_TEXT = "RYZ ClipSync — this snippet is now in your history.";

interface MenuState {
  x: number;
  y: number;
  item: ClipItem;
  historyIndex: number;
}

export default function App() {
  const [history, setHistory] = useState<ClipItem[]>([]);
  const [query, setQuery] = useState("");
  const [tab, setTab] = useState<"all" | "pinned">("all");
  const [page, setPage] = useState(1);
  const [rangeStartPage, setRangeStartPage] = useState(1);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [autoStartup, setAutoStartup] = useState(false);
  const [monitoring, setMonitoring] = useState(true);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);
  const [menu, setMenu] = useState<MenuState | null>(null);
  const [toast, setToast] = useState({ message: "Copied!", show: false });
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [exportOpen, setExportOpen] = useState(false);
  const [importOpen, setImportOpen] = useState(false);
  const [importFile, setImportFile] = useState<SelectBackupResult | null>(null);
  const [onboarding, setOnboarding] = useState(false);

  const searchRef = useRef<HTMLInputElement>(null);
  const contentRef = useRef<HTMLDivElement>(null);
  const lazyRef = useRef(false);
  const toastTimer = useRef<number | undefined>(undefined);

  const showToast = useCallback((message: string) => {
    setToast({ message, show: true });
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => {
      setToast((current) => ({ ...current, show: false }));
    }, 1600);
  }, []);

  const resetPaging = useCallback(() => {
    setPage(1);
    setRangeStartPage(1);
    if (contentRef.current) contentRef.current.scrollTop = 0;
  }, []);

  const applyHistory = useCallback(
    (items: ClipItem[]) => {
      setHistory(items);
      resetPaging();
    },
    [resetPaging],
  );

  // Initial load.
  useEffect(() => {
    let cancelled = false;

    (async () => {
      const [items, storedSettings, startup, monitor] = await Promise.all([
        api.getClipboardHistory().catch(() => [] as ClipItem[]),
        api.getSettings().catch(() => DEFAULT_SETTINGS),
        api.getAutoStartup().catch(() => false),
        api.getMonitoringStatus().catch(() => true),
      ]);
      if (cancelled) return;

      setHistory(items);
      setSettings(storedSettings);
      setAutoStartup(startup);
      setMonitoring(monitor);

      let seen = false;
      try {
        seen = localStorage.getItem(OB_KEY) === "1";
      } catch {
        seen = false;
      }
      if (!seen) setOnboarding(true);
    })();

    return () => {
      cancelled = true;
    };
  }, []);

  // Backend events.
  useEffect(() => {
    const unlisteners: Array<() => void> = [];
    let disposed = false;

    const keep = (promise: Promise<() => void>) => {
      promise.then((unlisten) => {
        if (disposed) unlisten();
        else unlisteners.push(unlisten);
      });
    };

    keep(
      onClipboardUpdated((items) => {
        setHistory(items);
        setPage(1);
        setRangeStartPage(1);
        if (contentRef.current) contentRef.current.scrollTop = 0;
      }),
    );
    keep(
      onMonitoringChanged((enabled) => {
        setMonitoring(enabled);
        setSettings((current) => ({ ...current, monitorClipboard: enabled }));
      }),
    );
    keep(
      onAutoStartupChanged((enabled) => {
        setAutoStartup(enabled);
      }),
    );
    keep(
      onShowToast((message) => {
        showToast(message);
      }),
    );

    return () => {
      disposed = true;
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, [showToast]);

  const scoped = useMemo(
    () => (tab === "pinned" ? history.filter((item) => item.pinned) : history),
    [history, tab],
  );

  const filtered = useMemo(() => {
    const term = query.trim().toLowerCase();
    if (!term) return scoped;

    return scoped.filter((item) => {
      if (item.type === "image") {
        const dimensions =
          item.width && item.height
            ? `${item.width}x${item.height} ${item.width}×${item.height}`
            : "";
        return (
          "image img photo picture screenshot".includes(term) || dimensions.includes(term)
        );
      }
      return item.text?.toLowerCase().includes(term) ?? false;
    });
  }, [scoped, query]);

  const searching = query.trim().length > 0;
  const totalPages = Math.max(1, Math.ceil(filtered.length / PAGE_SIZE));
  const currentPage = Math.min(page, totalPages);
  const startPage = Math.min(rangeStartPage, currentPage);
  const startIndex = (startPage - 1) * PAGE_SIZE;
  const endIndex = Math.min(currentPage * PAGE_SIZE, filtered.length);
  const visible = filtered.slice(startIndex, endIndex);

  const info =
    filtered.length === 0
      ? "0 items"
      : `${startIndex + 1}–${endIndex} of ${filtered.length.toLocaleString()}`;

  useEffect(() => {
    if (page > totalPages) {
      setPage(totalPages);
      setRangeStartPage(1);
    }
  }, [page, totalPages]);

  const handleScroll = () => {
    const element = contentRef.current;
    if (!element) return;
    if (
      element.scrollTop + element.clientHeight >= element.scrollHeight - 100 &&
      !lazyRef.current &&
      currentPage < totalPages
    ) {
      lazyRef.current = true;
      setPage(currentPage + 1);
      window.setTimeout(() => {
        lazyRef.current = false;
      }, 150);
    }
  };

  const goToPage = (next: number) => {
    const clamped = Math.min(Math.max(1, next), totalPages);
    setPage(clamped);
    setRangeStartPage(clamped);
    if (contentRef.current) contentRef.current.scrollTop = 0;
  };

  const changeSearch = (value: string) => {
    setQuery(value);
    setPage(1);
    setRangeStartPage(1);
    if (contentRef.current) contentRef.current.scrollTop = 0;
  };

  const changeTab = (next: "all" | "pinned") => {
    setTab(next);
    setPage(1);
    setRangeStartPage(1);
    if (contentRef.current) contentRef.current.scrollTop = 0;
  };

  async function copyItem(item: ClipItem) {
    let ok = false;
    if (item.type === "image") {
      ok = await api.copyImage(imageSource(item)).catch(() => false);
    } else {
      ok = await api.copyText(item.text ?? "").catch(() => false);
    }
    showToast(
      ok ? (item.type === "image" ? "Image Copied!" : "Copied!") : "Could not copy clip",
    );
  }

  async function copySilently(item: ClipItem) {
    if (item.type === "image") {
      await api.copyImage(imageSource(item)).catch(() => false);
    } else {
      await api.copyText(item.text ?? "").catch(() => false);
    }
  }

  function openMenu(event: MouseEvent, item: ClipItem) {
    event.preventDefault();
    const historyIndex = history.indexOf(item);
    setMenu({ x: event.clientX, y: event.clientY, item, historyIndex });
  }

  async function handleMenuAction(action: ContextAction) {
    const current = menu;
    setMenu(null);
    if (!current) return;

    const { item, historyIndex } = current;

    if (action === "copy") {
      await copyItem(item);
    } else if (action === "paste") {
      await copySilently(item);
      const delivered = await api.pasteIntoPrevious().catch(() => false);
      showToast(delivered ? "Pasted!" : "Copied — no previous app found");
    } else if (action === "pin") {
      if (historyIndex < 0) return;
      const next = await api.togglePin(historyIndex).catch(() => null);
      if (next) {
        const pinned = next[historyIndex]?.pinned;
        applyHistory(next);
        showToast(pinned ? "Pinned" : "Unpinned");
      }
    } else if (action === "open") {
      const opened = await api.openLink(item.text ?? "").catch(() => false);
      if (!opened) showToast("Not a valid link");
    } else if (action === "delete") {
      if (historyIndex < 0) return;
      const next = await api.deleteItem(historyIndex).catch(() => null);
      if (next) {
        applyHistory(next);
        showToast("Deleted");
      }
    }
  }

  async function handleToggle(key: keyof AppSettings, value: boolean) {
    const updated = await api.setSetting(key, value).catch(() => null);
    if (!updated) return;
    setSettings(updated);
    if (key === "monitorClipboard") setMonitoring(updated.monitorClipboard);
  }

  async function handleAutoStartup(enabled: boolean) {
    const ok = await api.setAutoStartup(enabled).catch(() => false);
    if (ok) setAutoStartup(enabled);
    else showToast("Could not update auto startup");
  }

  async function handleRetention(days: number) {
    const updated = await api.setSetting("retentionDays", days).catch(() => null);
    if (updated) setSettings(updated);
    const items = await api.applyRetention().catch(() => null);
    if (items) applyHistory(items);
    showToast(days === 0 ? "Clips are kept forever" : `Auto-deleting clips older than ${days}d`);
  }

  async function handleDeleteAll() {
    setConfirmOpen(false);
    const next = await api.deleteAll().catch(() => null);
    if (next) {
      applyHistory(next);
      showToast("Cleared");
    }
  }

  async function openExport() {
    if (history.length === 0) {
      showToast("Clipboard history is empty");
      return;
    }
    setExportOpen(true);
  }

  async function openImport() {
    try {
      const result = await api.selectBackupFile();
      if (result.canceled) return;
      if (!result.success) {
        showToast(result.error || "Could not read backup file");
        return;
      }
      setImportFile(result);
      setImportOpen(true);
    } catch (err) {
      showToast(err instanceof Error ? err.message : "Error selecting backup");
    }
  }

  async function handleRestored(result: ImportResult) {
    const items = await api.getClipboardHistory().catch(() => null);
    if (items) applyHistory(items);
    showToast(`Restored ${result.addedCount} items (${result.mode})!`);
  }

  async function copyDemoClip(): Promise<boolean> {
    await api.copyAndRecord(OB_DEMO_TEXT);
    const items = await api.getClipboardHistory();
    applyHistory(items);
    return items.some((item) => item.type === "text" && item.text === OB_DEMO_TEXT);
  }

  async function finishOnboarding(startup: boolean, skipSecrets: boolean) {
    try {
      localStorage.setItem(OB_KEY, "1");
    } catch {
      /* localStorage can be unavailable, the panel still closes */
    }
    setAutoStartup(startup);
    setSettings((current) => ({ ...current, skipSecrets }));
    await api.setAutoStartup(startup).catch(() => false);
    await api.setSetting("skipSecrets", skipSecrets).catch(() => null);
    setOnboarding(false);
  }

  // Keyboard shortcuts.
  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setMenu(null);
        setConfirmOpen(false);
        setExportOpen(false);
        setImportOpen(false);
        setSettingsOpen(false);
      }
      if ((event.ctrlKey || event.metaKey) && event.key === ",") {
        event.preventDefault();
        setSettingsOpen((value) => !value);
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "f") {
        event.preventDefault();
        searchRef.current?.focus();
      }
    };
    document.addEventListener("keydown", handler);
    return () => document.removeEventListener("keydown", handler);
  }, []);

  // Clicking anywhere dismisses the context menu.
  useEffect(() => {
    const handler = () => setMenu(null);
    document.addEventListener("click", handler);
    return () => document.removeEventListener("click", handler);
  }, []);

  const pinnedCount = useMemo(
    () => history.filter((item) => item.pinned).length,
    [history],
  );

  const emptyTitle = searching
    ? "No matches found"
    : tab === "pinned"
      ? "Nothing pinned yet"
      : "No items yet";
  const emptySub = searching
    ? "Try a different search term"
    : tab === "pinned"
      ? "Right-click any clip and choose Pin to keep it here"
      : "Copy something to get started";

  return (
    <div className="container">
      <TitleBar
        settingsOpen={settingsOpen}
        alwaysOnTop={alwaysOnTop}
        onToggleSettings={() => setSettingsOpen((value) => !value)}
        onTogglePin={async () => {
          const next = !alwaysOnTop;
          setAlwaysOnTop(next);
          await api.setAlwaysOnTop(next).catch(() => false);
        }}
        onMinimize={() => {
          void api.minimizeWindow();
        }}
        onClose={() => {
          void api.closeWindow();
        }}
      />

      <ConfirmModal
        open={confirmOpen}
        onClose={() => setConfirmOpen(false)}
        onConfirm={handleDeleteAll}
      />

      <ExportModal open={exportOpen} onClose={() => setExportOpen(false)} onToast={showToast} />
      <ImportModal
        open={importOpen}
        file={importFile}
        onClose={() => {
          setImportOpen(false);
          setImportFile(null);
        }}
        onRestored={handleRestored}
      />

      <div className="header">
        <div className="search-box">
          <input
            ref={searchRef}
            type="text"
            id="searchInput"
            placeholder="Search clipboard..."
            value={query}
            onChange={(event) => changeSearch(event.target.value)}
          />
          <span className="search-icon">
            <SearchIcon />
          </span>
        </div>
      </div>

      <div className="tab-bar" role="tablist">
        <button
          className={`tab-btn${tab === "all" ? " active" : ""}`}
          id="tabAll"
          role="tab"
          aria-selected={tab === "all"}
          data-tab="all"
          onClick={() => changeTab("all")}
        >
          All
          <span className="tab-count" id="tabAllCount">
            {history.length.toLocaleString()}
          </span>
        </button>
        <button
          className={`tab-btn${tab === "pinned" ? " active" : ""}`}
          id="tabPinned"
          role="tab"
          aria-selected={tab === "pinned"}
          data-tab="pinned"
          onClick={() => changeTab("pinned")}
        >
          <PinTabIcon />
          Pinned
          <span className="tab-count" id="tabPinnedCount">
            {pinnedCount.toLocaleString()}
          </span>
        </button>
      </div>

      <div className="toolbar">
        <div className="status-indicator">
          <span className={`status-dot${monitoring ? "" : " paused"}`} id="statusDot" />
          <span className="stats" id="statsText">
            <span className="count">{filtered.length.toLocaleString()}</span>{" "}
            {filtered.length === 1 ? "item" : "items"}
          </span>
        </div>
        <div className="toolbar-actions">
          <button
            className="btn-delete-all"
            id="deleteAllBtn"
            onClick={() => {
              if (history.length === 0) return;
              setConfirmOpen(true);
            }}
          >
            <TrashIcon />
            Clear
          </button>
        </div>
      </div>

      <div className="content" id="contentArea" ref={contentRef} onScroll={handleScroll}>
        <ClipList
          items={visible}
          startIndex={startIndex}
          searching={searching}
          emptyTitle={emptyTitle}
          emptySub={emptySub}
          pinnedView={tab === "pinned"}
          onCopy={copyItem}
          onContextMenu={openMenu}
        />
      </div>

      <Pagination
        info={info}
        page={currentPage}
        totalPages={totalPages}
        onPage={goToPage}
        onInputChange={goToPage}
      />

      <SettingsPanel
        open={settingsOpen}
        settings={settings}
        autoStartup={autoStartup}
        onClose={() => setSettingsOpen(false)}
        onToggle={handleToggle}
        onAutoStartup={handleAutoStartup}
        onRetention={handleRetention}
        onExport={openExport}
        onImport={openImport}
      />

      <Onboarding
        show={onboarding}
        settings={settings}
        autoStartup={autoStartup}
        onCopyDemo={copyDemoClip}
        onFinish={finishOnboarding}
      />

      <ContextMenu
        position={menu ? { x: menu.x, y: menu.y } : null}
        pinned={!!menu?.item.pinned}
        canOpen={!!menu && menu.item.type === "text" && isHttpUrl(menu.item.text)}
        onAction={handleMenuAction}
      />

      <Toast message={toast.message} show={toast.show} />

      <div className="developer-credit">
        Developed By <span className="accent">R ! Y 4 Z</span>
      </div>
    </div>
  );
}
