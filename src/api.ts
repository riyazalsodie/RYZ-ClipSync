import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

import type {
  AppSettings,
  ClipItem,
  ExportResult,
  ImportResult,
  SelectBackupResult,
} from "./types";

export const api = {
  getClipboardHistory: () => invoke<ClipItem[]>("get_clipboard_history"),
  getRecentItems: (limit = 5) => invoke<ClipItem[]>("get_recent_items", { limit }),
  deleteItem: (index: number) => invoke<ClipItem[]>("delete_item", { index }),
  deleteAll: () => invoke<ClipItem[]>("delete_all"),
  copyText: (text: string) => invoke<boolean>("copy_text", { text }),
  copyAndRecord: (text: string) => invoke<boolean>("copy_and_record", { text }),
  copyImage: (imageSource: string) => invoke<boolean>("copy_image", { imageSource }),
  pasteIntoPrevious: () => invoke<boolean>("paste_into_previous"),
  openLink: (url: string) => invoke<boolean>("open_link", { url }),
  togglePin: (index: number) => invoke<ClipItem[]>("toggle_pin", { index }),
  previewItem: (index: number) => invoke<boolean>("preview_item", { index }),
  applyRetention: () => invoke<ClipItem[]>("apply_retention"),
  getSettings: () => invoke<AppSettings>("get_settings"),
  setSetting: (key: string, value: boolean | number) =>
    invoke<AppSettings>("set_setting", { key, value }),
  minimizeWindow: () => invoke<boolean>("minimize_window"),
  closeWindow: () => invoke<boolean>("close_window"),
  setAlwaysOnTop: (enabled: boolean) => invoke<boolean>("set_always_on_top", { enabled }),
  getAutoStartup: () => invoke<boolean>("get_auto_startup"),
  setAutoStartup: (enabled: boolean) => invoke<boolean>("set_auto_startup", { enabled }),
  getMonitoringStatus: () => invoke<boolean>("get_monitoring_status"),
  trayAction: (action: string) => invoke<void>("tray_action", { action }),
  resizeTray: (height: number) => invoke<void>("resize_tray", { height }),
  exportBackup: (options: {
    encrypt: boolean;
    password: string;
    includeImages: boolean;
  }) => invoke<ExportResult>("export_backup", options),
  selectBackupFile: () => invoke<SelectBackupResult>("select_backup_file"),
  importBackup: (options: { filePath: string; password: string; mode: string }) =>
    invoke<ImportResult>("import_backup", options),
};

export function onClipboardUpdated(callback: (history: ClipItem[]) => void): Promise<UnlistenFn> {
  return listen<ClipItem[]>("clipboard-updated", (event) => callback(event.payload));
}

export function onTrayClipboardUpdated(
  callback: (history: ClipItem[]) => void,
): Promise<UnlistenFn> {
  return listen<ClipItem[]>("tray-clipboard-updated", (event) => callback(event.payload));
}

export function onMonitoringChanged(callback: (enabled: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("monitoring-changed", (event) => callback(event.payload));
}

export function onAutoStartupChanged(callback: (enabled: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("auto-startup-changed", (event) => callback(event.payload));
}

export function onShowToast(callback: (message: string) => void): Promise<UnlistenFn> {
  return listen<string>("show-toast", (event) => callback(event.payload));
}
