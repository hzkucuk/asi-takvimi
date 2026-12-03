export type ToastKind = "info" | "error";
export interface ToastItem { id: number; kind: ToastKind; text: string }

export const toasts = $state<{ list: ToastItem[] }>({ list: [] });
let nextId = 1;

export function showToast(text: string, kind: ToastKind = "info"): void {
  const id = nextId++;
  toasts.list = [...toasts.list.slice(-2), { id, kind, text }];
  setTimeout(() => dismissToast(id), kind === "error" ? 7000 : 3500);
}

export function dismissToast(id: number): void {
  toasts.list = toasts.list.filter((t) => t.id !== id);
}
