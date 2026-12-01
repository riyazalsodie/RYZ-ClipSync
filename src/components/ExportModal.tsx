import { useEffect, useState } from "react";

import { api } from "../api";
import { EyeIcon, EyeOffIcon, UploadIcon } from "./icons";

interface ExportModalProps {
  open: boolean;
  onClose: () => void;
  onToast: (message: string) => void;
}

export function ExportModal({ open, onClose, onToast }: ExportModalProps) {
  const [encrypt, setEncrypt] = useState(true);
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [includeImages, setIncludeImages] = useState(true);
  const [showPassword, setShowPassword] = useState(false);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!open) return;
    setEncrypt(true);
    setPassword("");
    setConfirm("");
    setIncludeImages(true);
    setShowPassword(false);
    setError("");
    setBusy(false);
  }, [open]);

  async function handleExport() {
    if (encrypt) {
      if (!password.trim()) {
        setError("Please enter an encryption password.");
        return;
      }
      if (password.length < 4) {
        setError("Password must be at least 4 characters.");
        return;
      }
      if (password !== confirm) {
        setError("Passwords do not match.");
        return;
      }
    }

    setError("");
    setBusy(true);
    try {
      const result = await api.exportBackup({ encrypt, password, includeImages });
      if (result.canceled) return;
      if (result.success) {
        onClose();
        onToast(`Exported ${result.itemCount} items!`);
      } else {
        setError(result.error || "Failed to export backup.");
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
      id="exportModal"
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="modal modal-wide">
        <div className="modal-icon export-icon">
          <UploadIcon />
        </div>
        <h3>Export Backup</h3>
        <p>Save your clipboard history, screenshots, and settings into a secure container.</p>
        <div className="modal-form">
          <label className="form-check-row">
            <input
              type="checkbox"
              id="exportEncryptToggle"
              checked={encrypt}
              onChange={(event) => {
                setEncrypt(event.target.checked);
                setError("");
              }}
            />
            <span className="cyber-checkbox">
              <svg viewBox="0 0 12 10" className="cyber-check-icon">
                <polyline points="1.5 6 4.5 9 10.5 1" />
              </svg>
            </span>
            <span className="check-label">Encrypt with AES-256 password</span>
          </label>

          <div className="password-group" id="exportPasswordGroup" hidden={!encrypt}>
            <div className="input-with-icon">
              <input
                type={showPassword ? "text" : "password"}
                id="exportPasswordInput"
                placeholder="Encryption password..."
                autoComplete="new-password"
                value={password}
                onChange={(event) => setPassword(event.target.value)}
              />
              <button
                type="button"
                className="toggle-pwd-btn"
                id="toggleExportPwdBtn"
                title="Show or hide password"
                aria-label="Show or hide password"
                onClick={() => setShowPassword((value) => !value)}
              >
                {showPassword ? <EyeOffIcon /> : <EyeIcon />}
              </button>
            </div>
            <div className="input-with-icon" style={{ marginTop: 8 }}>
              <input
                type={showPassword ? "text" : "password"}
                id="exportPasswordConfirm"
                placeholder="Confirm password..."
                autoComplete="new-password"
                value={confirm}
                onChange={(event) => setConfirm(event.target.value)}
              />
            </div>
            <div className="form-tip">Without this password, the backup cannot be recovered.</div>
          </div>

          <label className="form-check-row" style={{ marginTop: 10 }}>
            <input
              type="checkbox"
              id="exportIncludeImages"
              checked={includeImages}
              onChange={(event) => setIncludeImages(event.target.checked)}
            />
            <span className="cyber-checkbox">
              <svg viewBox="0 0 12 10" className="cyber-check-icon">
                <polyline points="1.5 6 4.5 9 10.5 1" />
              </svg>
            </span>
            <span className="check-label">Include saved screenshots &amp; images</span>
          </label>

          <div className="modal-error-msg" id="exportErrorMsg" hidden={!error}>
            {error}
          </div>
        </div>
        <div className="modal-buttons">
          <button className="btn-cancel" id="cancelExportBtn" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn-primary-action"
            id="confirmExportBtn"
            disabled={busy}
            onClick={handleExport}
          >
            {busy ? "Exporting..." : "Export"}
          </button>
        </div>
      </div>
    </div>
  );
}
