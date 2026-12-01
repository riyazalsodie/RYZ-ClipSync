export type ClipType = "text" | "image";

export interface ClipItem {
  id?: string;
  type: ClipType;
  text?: string;
  html?: string;
  dataUrl?: string;
  timestamp: number;
  count?: number;
  pinned?: boolean;
  redacted?: boolean;
  reason?: string;
  badge?: string;
  hash?: string;
  imagePath?: string;
  thumbnail?: string;
  width?: number;
  height?: number;
}

export interface AppSettings {
  skipSecrets: boolean;
  captureImages: boolean;
  mergeDuplicates: boolean;
  captureHtml: boolean;
  pasteIntoPrevious: boolean;
  monitorClipboard: boolean;
  retentionDays: number;
}

export const DEFAULT_SETTINGS: AppSettings = {
  skipSecrets: true,
  captureImages: true,
  mergeDuplicates: true,
  captureHtml: true,
  pasteIntoPrevious: true,
  monitorClipboard: true,
  retentionDays: 0,
};

export interface BackupMetadata {
  itemCount: number;
  imageCount: number;
  createdAt?: number;
  appVersion?: string;
}

export interface ExportResult {
  success: boolean;
  canceled: boolean;
  filePath?: string;
  itemCount: number;
  imageCount: number;
  encrypted: boolean;
  error?: string;
}

export interface SelectBackupResult {
  success: boolean;
  canceled: boolean;
  filePath?: string;
  fileName?: string;
  isEncrypted: boolean;
  metadata?: BackupMetadata;
  error?: string;
}

export interface ImportResult {
  success: boolean;
  mode: string;
  addedCount: number;
  totalCount: number;
  error?: string;
}
