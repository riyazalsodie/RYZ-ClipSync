import { useEffect, useState } from "react";

import { FirstPageIcon, LastPageIcon, NextPageIcon, PrevPageIcon } from "./icons";

interface PaginationProps {
  info: string;
  page: number;
  totalPages: number;
  onPage: (page: number) => void;
  onInputChange: (value: number) => void;
}

export function Pagination({
  info,
  page,
  totalPages,
  onPage,
  onInputChange,
}: PaginationProps) {
  const empty = totalPages <= 1 && info === "0 items";
  const atFirst = page === 1;
  const atLast = page >= totalPages;
  const [draft, setDraft] = useState(String(page));

  useEffect(() => {
    setDraft(String(page));
  }, [page]);

  const commitDraft = () => {
    const next = Number(draft);
    onInputChange(Number.isFinite(next) && next >= 1 ? next : 1);
  };

  return (
    <div className="pagination-bar" id="paginationBar">
      <div className="pagination-info" id="paginationInfo">
        {info}
      </div>
      <div className="pagination-controls">
        <button
          className="page-nav-btn"
          id="firstPageBtn"
          title="First Page"
          aria-label="First page"
          disabled={empty || atFirst}
          onClick={() => onPage(1)}
        >
          <FirstPageIcon />
        </button>
        <button
          className="page-nav-btn"
          id="prevPageBtn"
          title="Previous Page"
          aria-label="Previous page"
          disabled={empty || atFirst}
          onClick={() => onPage(page - 1)}
        >
          <PrevPageIcon />
        </button>
        <span className="page-indicator">
          <input
            type="number"
            id="pageInput"
            min={1}
            value={draft}
            title="Go to page"
            onChange={(event) => setDraft(event.target.value)}
            onBlur={commitDraft}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                commitDraft();
                event.currentTarget.blur();
              }
            }}
          />
          <span className="page-total" id="pageTotal">
            / {totalPages.toLocaleString()}
          </span>
        </span>
        <button
          className="page-nav-btn"
          id="nextPageBtn"
          title="Next Page"
          aria-label="Next page"
          disabled={empty || atLast}
          onClick={() => onPage(page + 1)}
        >
          <NextPageIcon />
        </button>
        <button
          className="page-nav-btn"
          id="lastPageBtn"
          title="Last Page"
          aria-label="Last page"
          disabled={empty || atLast}
          onClick={() => onPage(totalPages)}
        >
          <LastPageIcon />
        </button>
      </div>
    </div>
  );
}
