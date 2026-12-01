import type { MouseEvent } from "react";

import type { ClipItem } from "../types";
import { formatTimestamp } from "../utils";
import { ClockIcon, ClipboardIcon, ImageIcon, PinTabIcon } from "./icons";

interface ClipListProps {
  items: ClipItem[];
  startIndex: number;
  searching: boolean;
  emptyTitle: string;
  emptySub: string;
  pinnedView: boolean;
  onCopy: (item: ClipItem) => void;
  onContextMenu: (event: MouseEvent, item: ClipItem) => void;
}

function PinBadge() {
  return (
    <span className="pin-badge" title="Pinned" aria-label="Pinned">
      <PinTabIcon />
    </span>
  );
}

function ClipCard({
  item,
  globalIndex,
  offset,
  searching,
  onCopy,
  onContextMenu,
}: {
  item: ClipItem;
  globalIndex: number;
  offset: number;
  searching: boolean;
  onCopy: (item: ClipItem) => void;
  onContextMenu: (event: MouseEvent, item: ClipItem) => void;
}) {
  const animation = searching
    ? "slideIn 0.15s ease both"
    : `slideIn 0.25s ease ${Math.min(offset * 0.02, 0.2)}s both`;

  if (item.type === "image") {
    const dimensions =
      item.width && item.height ? (
        <span className="image-dim">
          {item.width}×{item.height}
        </span>
      ) : null;

    return (
      <div
        className={`clipboard-item clipboard-item-image${item.pinned ? " is-pinned" : ""}`}
        style={{ animation }}
        onDoubleClick={() => onCopy(item)}
        onContextMenu={(event) => onContextMenu(event, item)}
      >
        <span className="item-number">#{globalIndex + 1}</span>
        {item.pinned ? <PinBadge /> : null}
        <div className="image-badge">
          <ImageIcon />
          <span>IMAGE</span>
          {dimensions}
        </div>
        <div className="image-preview-wrapper">
          <img
            className="image-preview"
            src={item.thumbnail || item.dataUrl || ""}
            alt="Copied image"
            loading="lazy"
          />
        </div>
        <div className="meta">
          <span className="timestamp">
            <ClockIcon />
            {formatTimestamp(item.timestamp)}
          </span>
          <span className="copy-hint" onClick={() => onCopy(item)}>
            Tap
          </span>
        </div>
      </div>
    );
  }

  return (
    <div
      className={`clipboard-item${item.redacted ? " is-redacted" : ""}${
        item.pinned ? " is-pinned" : ""
      }`}
      style={{ animation }}
      onDoubleClick={() => onCopy(item)}
      onContextMenu={(event) => onContextMenu(event, item)}
    >
      <span className="item-number">#{globalIndex + 1}</span>
      {item.pinned ? <PinBadge /> : null}
      <div className="text">
        {item.text}
        {item.redacted ? (
          <span className="redacted-note">
            {item.badge || `${item.reason || "Secret"} — not saved`}
          </span>
        ) : null}
      </div>
      <div className="meta">
        <span className="timestamp">
          <ClockIcon />
          {formatTimestamp(item.timestamp)}
        </span>
        {item.count && item.count > 1 ? (
          <span className="dup-count">×{item.count}</span>
        ) : null}
        <span className="copy-hint" onClick={() => onCopy(item)}>
          Tap
        </span>
      </div>
    </div>
  );
}

export function ClipList({
  items,
  startIndex,
  searching,
  emptyTitle,
  emptySub,
  pinnedView,
  onCopy,
  onContextMenu,
}: ClipListProps) {
  if (items.length === 0) {
    return (
      <div className="clipboard-list">
        <div className="empty-state">
          <div className="empty-icon">
            {pinnedView && !searching ? <PinTabIcon /> : <ClipboardIcon />}
          </div>
          <p>{emptyTitle}</p>
          <p className="sub">{emptySub}</p>
        </div>
      </div>
    );
  }

  return (
    <div className="clipboard-list">
      {items.map((item, offset) => {
        const globalIndex = startIndex + offset;
        return (
          <ClipCard
            key={`${item.id ?? item.timestamp}-${globalIndex}`}
            item={item}
            globalIndex={globalIndex}
            offset={offset}
            searching={searching}
            onCopy={onCopy}
            onContextMenu={onContextMenu}
          />
        );
      })}
    </div>
  );
}
