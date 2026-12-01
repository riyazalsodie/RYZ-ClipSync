import type { AppSettings } from "../types";
import { CloseIcon, DownloadIcon, UploadIcon } from "./icons";

interface SettingsPanelProps {
  open: boolean;
  settings: AppSettings;
  autoStartup: boolean;
  onClose: () => void;
  onToggle: (key: keyof AppSettings, value: boolean) => void;
  onAutoStartup: (enabled: boolean) => void;
  onRetention: (days: number) => void;
  onExport: () => void;
  onImport: () => void;
}

function ToggleRow({
  name,
  description,
  setting,
  checked,
  onChange,
}: {
  name: string;
  description: string;
  setting?: string;
  checked: boolean;
  onChange: (value: boolean) => void;
}) {
  return (
    <label className="set-row">
      <span className="set-text">
        <span className="set-name">{name}</span>
        <span className="set-desc">{description}</span>
      </span>
      <span className="toggle-switch">
        <input
          type="checkbox"
          checked={checked}
          data-setting={setting}
          onChange={(event) => onChange(event.target.checked)}
        />
        <span className="toggle-slider" />
      </span>
    </label>
  );
}

export function SettingsPanel({
  open,
  settings,
  autoStartup,
  onClose,
  onToggle,
  onAutoStartup,
  onRetention,
  onExport,
  onImport,
}: SettingsPanelProps) {
  return (
    <div className={`settings-panel${open ? " show" : ""}`} id="settingsPanel">
      <div className="settings-head">
        <h2 className="settings-title">Settings</h2>
        <button
          className="icon-btn"
          id="settingsCloseBtn"
          title="Close"
          aria-label="Close settings"
          onClick={onClose}
        >
          <CloseIcon />
        </button>
      </div>

      <div className="settings-body">
        <p className="settings-group-label">Privacy</p>
        <ToggleRow
          name="Skip passwords & keys"
          description="Never store tokens, private keys or credentials"
          setting="skipSecrets"
          checked={settings.skipSecrets}
          onChange={(value) => onToggle("skipSecrets", value)}
        />

        <p className="settings-group-label">Capture</p>
        <ToggleRow
          name="Watch the clipboard"
          description="Master switch for recording new clips"
          setting="monitorClipboard"
          checked={settings.monitorClipboard}
          onChange={(value) => onToggle("monitorClipboard", value)}
        />
        <ToggleRow
          name="Capture images"
          description="Screenshots and copied pictures"
          setting="captureImages"
          checked={settings.captureImages}
          onChange={(value) => onToggle("captureImages", value)}
        />
        <ToggleRow
          name="Keep rich text"
          description="Preserve formatting when pasting back"
          setting="captureHtml"
          checked={settings.captureHtml}
          onChange={(value) => onToggle("captureHtml", value)}
        />
        <ToggleRow
          name="Merge duplicates"
          description="Count repeats instead of stacking them"
          setting="mergeDuplicates"
          checked={settings.mergeDuplicates}
          onChange={(value) => onToggle("mergeDuplicates", value)}
        />

        <p className="settings-group-label">Behaviour</p>
        <ToggleRow
          name="Paste into previous app"
          description="Send Ctrl+V back where you came from"
          setting="pasteIntoPrevious"
          checked={settings.pasteIntoPrevious}
          onChange={(value) => onToggle("pasteIntoPrevious", value)}
        />

        <p className="settings-group-label">Startup</p>
        <label className="set-row">
          <span className="set-text">
            <span className="set-name">Auto startup</span>
            <span className="set-desc">Launch with Windows and open in the tray</span>
          </span>
          <span className="toggle-switch">
            <input
              type="checkbox"
              id="settingsAutoStartup"
              checked={autoStartup}
              onChange={(event) => onAutoStartup(event.target.checked)}
            />
            <span className="toggle-slider" />
          </span>
        </label>

        <p className="settings-group-label">Retention</p>
        <div className="set-row set-row-block">
          <span className="set-text">
            <span className="set-name">Auto-delete old clips</span>
            <span className="set-desc">
              A clip is deleted once it is this old. Pinned is always kept.
            </span>
          </span>
          <div className="retention-chips" id="retentionChips">
            {[
              { days: 0, label: "Never" },
              { days: 1, label: "1 day" },
              { days: 7, label: "7 days" },
              { days: 30, label: "30 days" },
            ].map((chip) => (
              <button
                key={chip.days}
                className={`chip${settings.retentionDays === chip.days ? " active" : ""}`}
                data-days={chip.days}
                onClick={() => onRetention(chip.days)}
              >
                {chip.label}
              </button>
            ))}
          </div>
        </div>

        <p className="settings-group-label">Backup &amp; Restore</p>
        <div className="set-row set-row-block">
          <span className="set-text">
            <span className="set-name">Encrypted Backup Containers</span>
            <span className="set-desc">
              Export or restore clips, screenshots &amp; settings (.clipsyncbak)
            </span>
          </span>
          <div className="backup-actions-container">
            <button className="backup-btn" id="btnExportBackup" type="button" onClick={onExport}>
              <UploadIcon />
              Export
            </button>
            <button className="backup-btn" id="btnImportBackup" type="button" onClick={onImport}>
              <DownloadIcon />
              Restore
            </button>
          </div>
        </div>

        <p
          className="settings-foot-note"
          id="settingsSkippedNote"
          hidden={settings.skipSecrets}
        >
          Password and API-key filtering is off. Anything you copy will be stored verbatim.
        </p>
      </div>
    </div>
  );
}
