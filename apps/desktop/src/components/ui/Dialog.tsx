import { type ReactNode, useEffect, useRef } from 'react';
import { CloseIcon } from '../Icons';

export interface DialogProps {
  isOpen: boolean;
  onClose: () => void;
  title: string;
  titleId: string;
  closeLabel: string;
  children: ReactNode;
}

/** Accessible workbench modal dialog handling Escape-key dismissal and focus return. */
export function Dialog({
  isOpen,
  onClose,
  title,
  titleId,
  closeLabel,
  children,
}: DialogProps) {
  const closeButtonRef = useRef<HTMLButtonElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!isOpen) {
      return;
    }
    previousFocusRef.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const focusTimer = window.setTimeout(() => {
      closeButtonRef.current?.focus();
    }, 0);

    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === 'Escape') {
        event.preventDefault();
        onClose();
      }
    }

    window.addEventListener('keydown', handleKeyDown);
    return () => {
      window.clearTimeout(focusTimer);
      window.removeEventListener('keydown', handleKeyDown);
      previousFocusRef.current?.focus();
    };
  }, [isOpen, onClose]);

  if (!isOpen) {
    return null;
  }

  return (
    <div
      className="dialog-backdrop"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        className="dialog-surface"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <div className="dialog-header">
          <h2 id={titleId} className="dialog-title">
            {title}
          </h2>
          <button
            ref={closeButtonRef}
            type="button"
            className="secondary-button dialog-close-btn"
            aria-label={closeLabel}
            onClick={onClose}
          >
            <CloseIcon size={16} />
            <span>{closeLabel}</span>
          </button>
        </div>
        <div className="dialog-body">{children}</div>
      </div>
    </div>
  );
}
