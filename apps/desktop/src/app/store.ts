import { create } from "zustand";
import type { AppPage } from "@/shared/types/tracker";

interface UiState {
  page: AppPage;
  sidebarCollapsed: boolean;
  selectedDate: string;
  selectedTaskId: string | null;
  editorOpen: boolean;
  editorTaskId: string | null;
  searchOpen: boolean;
  confirm: ConfirmState | null;
  entriesTaskId: string | null;
  setPage: (page: AppPage) => void;
  toggleSidebar: () => void;
  setSelectedDate: (date: string) => void;
  setSelectedTaskId: (id: string | null) => void;
  openCreate: () => void;
  openEdit: (id: string) => void;
  closeEditor: () => void;
  setSearchOpen: (open: boolean) => void;
  setConfirm: (confirm: ConfirmState | null) => void;
  setEntriesTaskId: (id: string | null) => void;
}

export interface ConfirmState {
  title: string;
  description: string;
  confirmLabel: string;
  danger?: boolean;
  onConfirm: () => void;
}

export const useUiStore = create<UiState>((set) => ({
  page: "today",
  sidebarCollapsed: false,
  selectedDate: "",
  selectedTaskId: null,
  editorOpen: false,
  editorTaskId: null,
  searchOpen: false,
  confirm: null,
  entriesTaskId: null,
  setPage: (page) => set({ page }),
  toggleSidebar: () => set((state) => ({ sidebarCollapsed: !state.sidebarCollapsed })),
  setSelectedDate: (selectedDate) => set({ selectedDate }),
  setSelectedTaskId: (selectedTaskId) => set({ selectedTaskId }),
  openCreate: () => set({ editorOpen: true, editorTaskId: null }),
  openEdit: (editorTaskId) => set({ editorOpen: true, editorTaskId }),
  closeEditor: () => set({ editorOpen: false, editorTaskId: null }),
  setSearchOpen: (searchOpen) => set({ searchOpen }),
  setConfirm: (confirm) => set({ confirm }),
  setEntriesTaskId: (entriesTaskId) => set({ entriesTaskId }),
}));
