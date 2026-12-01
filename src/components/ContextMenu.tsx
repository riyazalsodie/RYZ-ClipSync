import { useLayoutEffect, useRef, useState } from "react";

import { CopyIcon, ExternalIcon, PasteIcon, PinTabIcon, TrashIcon } from "./icons";

export type ContextAction = "copy" | "paste" | "pin" | "open" | "delete";

interface ContextMenuProps {
  position: { x: number; y: number } | null;
  pinned: boolean;
  canOpen: boolean;
  onAction: (action: ContextAction) => void;
}

export function ContextMenu({ position, pinned, canOpen, onAction }: ContextMenuProps) {
  const menuRef = useRef<HTMLDivElement>(null);
  const [adjusted, setAdjusted] = useState({ x: 0, y: 0 });

  useLayoutEffect(() => {
    if (!position || !menuRef.current) return;
    const rect = menuRef.current.getBoundingClientRect();
    let x = position.x;
    let y = position.y;
    if (x + rect.width > window.innerWidth) x = window.innerWidth - rect.width - 8;
    if (y + rect.height > window.innerHeight) y = window.innerHeight - rect.height - 8;
    setAdjusted({ x: Math.max(8, x), y: Math.max(8, y) });
  }, [position]);

  return (
    <div
      ref={menuRef}
      className={`context-menu${position ? " show" : ""}`}
      id="contextMenu"
      style={{ left: adjusted.x, top: adjusted.y }}
    >
      <div className="context-menu-item" data-action="copy" onClick={() => onAction("copy")}>
        <CopyIcon />
        Copy
      </div>
      <div className="context-menu-item" data-action="paste" onClick={() => onAction("paste")}>
        <PasteIcon />
        Paste into previous app
      </div>
      <div className="context-menu-item" data-action="pin" onClick={() => onAction("pin")}>
        <PinTabIcon />
        <span id="ctxPinLabel">{pinned ? "Unpin" : "Pin"}</span>
      </div>
      {canOpen ? (
        <div className="context-menu-item" data-action="open" onClick={() => onAction("open")}>
          <ExternalIcon />
          Open link
        </div>
      ) : null}
      <div className="context-menu-divider" />
      <div
        className="context-menu-item danger"
        data-action="delete"
        onClick={() => onAction("delete")}
      >
        <TrashIcon />
        Delete
      </div>
    </div>
  );
}
