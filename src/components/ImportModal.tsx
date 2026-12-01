import { useEffect, useState } from "react";

import { api } from "../api";
import type { ImportResult, SelectBackupResult } from "../types";
import { DownloadIcon, EyeIcon, EyeOffIcon } from "./icons";

interface ImportModalProps {
  open: boolean;
  file: SelectBackupResult | null;
  onClose: () => void;
  onRestored: (result: ImportResult) => void;
}

export function ImportModal({ open, file, onClose, onRestored }: ImportModalProps) {
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [mode, setMode] = useState<"merge" | "replace">("merge");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!open) return;
    setPassword("");
    setShowPassword(false);
    setMode("merge");
    setError("");
    setBusy(false);
  }, [open, file?.filePath]);

  const encrypted = !!file?.isEncrypted;
  const itemCount = file?.metadata?.itemCount ?? 0;

  async function handleRestore() {
    if (!file?.filePath) return;
    if (encrypted && !password.trim()) {
      setError("Please enter the decryption password.");
      return;
    }

    setError("");
    setBusy(true);
    try {
      const result = await api.importBackup({
        filePath: file.filePath,
        password,
        mode,
      });
      if (result.success) {
        onRestored(result);
        onClose();
      } else {
        setError(result.error || "Failed to restore backup.");
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div
      className={`modal-overlay${open ? " show" : ""}`}
      id="importModal"
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="modal modal-wide">
        <div className="modal-icon import-icon">
          <DownloadIcon />
        </div>
        <h3 id="importModalTitle">Restore Backup</h3>
        <div>
          <span className="backup-file-badge" id="importFileBadge">
            {file?.fileName ?? "backup.clipsyncbak"} ({itemCount} items)
          </span>
        </div>
        <p id="importModalSubtitle">
          {encrypted
            ? "This backup is encrypted. Enter password to restore."
            : "Choose how to restore your backup."}
        </p>
        <div className="modal-form">
          <div className="password-group" id="importPasswordGroup" hidden={!encrypted}>
            <label className="input-label">Backup Password</label>
            <div className="input-with-icon">
              <input
                type={showPassword ? "text" : "password"}
                id="importPasswordInput"
                placeholder="Password to decrypt..."
                autoComplete="current-password"
                value={password}
                onChange={(event) => setPassword(event.target.value)}
              />
              <button
                type="button"
                className="toggle-pwd-btn"
                id="toggleImportPwdBtn"
                title="Show or hide password"
                aria-label="Show or hide password"
                onClick={() => setShowPassword((value) => !value)}
              >
                {showPassword ? <EyeOffIcon /> : <EyeIcon />}
              </button>
            </div>
          </div>

          <div className="restore-mode-group">
            <label className={`mode-radio-card${mode === "merge" ? " active" : ""}`}>
              <input
                type="radio"
                name="restoreMode"
                value="merge"
                checked={mode === "merge"}
                onChange={() => setMode("merge")}
              />
              <span className="cyber-radio">
                <span className="cyber-radio-dot" />
              </span>
              <div className="mode-info">
                <span className="mode-title">Merge (Recommended)</span>
                <span className="mode-desc">
                  Add new clips to current history without overwriting
                </span>
              </div>
            </label>
            <label className={`mode-radio-card${mode === "replace" ? " active" : ""}`}>
              <input
                type="radio"
                name="restoreMode"
                value="replace"
                checked={mode === "replace"}
                onChange={() => setMode("replace")}
              />
              <span className="cyber-radio">
                <span className="cyber-radio-dot" />
              </span>
              <div className="mode-info">
                <span className="mode-title">Full Replace</span>
                <span className="mode-desc">
                  Overwrite existing clips and restore exact state
                </span>
              </div>
            </label>
          </div>

          <div className="modal-error-msg" id="importErrorMsg" hidden={!error}>
            {error}
          </div>
        </div>
        <div className="modal-buttons">
          <button className="btn-cancel" id="cancelImportBtn" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn-primary-action"
            id="confirmImportBtn"
            disabled={busy}
            onClick={handleRestore}
          >
            {busy ? "Restoring..." : "Restore"}
          </button>
        </div>
      </div>
    </div>
  );
}
