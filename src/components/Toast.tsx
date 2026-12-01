import { CheckIcon } from "./icons";

interface ToastProps {
  message: string;
  show: boolean;
}

export function Toast({ message, show }: ToastProps) {
  return (
    <div className={`toast${show ? " show" : ""}`} id="toast">
      <CheckIcon />
      <span id="toastText">{message}</span>
    </div>
  );
}
