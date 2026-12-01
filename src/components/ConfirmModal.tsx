interface ConfirmModalProps {
  open: boolean;
  onClose: () => void;
  onConfirm: () => void;
}

export function ConfirmModal({ open, onClose, onConfirm }: ConfirmModalProps) {
  return (
    <div
      className={`modal-overlay${open ? " show" : ""}`}
      id="confirmModal"
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="modal">
        <div className="modal-icon">
          <svg viewBox="0 0 24 24">
            <polyline points="3 6 5 6 21 6" />
            <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
          </svg>
        </div>
        <h3>Clear History?</h3>
        <p>This will permanently delete all clip history. This action cannot be undone.</p>
        <div className="modal-buttons">
          <button className="btn-cancel" id="cancelDeleteBtn" onClick={onClose}>
            Cancel
          </button>
          <button className="btn-confirm-delete" id="confirmDeleteBtn" onClick={onConfirm}>
            Delete All
          </button>
        </div>
      </div>
    </div>
  );
}
