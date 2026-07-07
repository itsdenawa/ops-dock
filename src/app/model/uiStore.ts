import { create } from "zustand";
import type { Screen } from "./navigation";

type UiState = {
  activeScreen: Screen;
  selectedProjectId: string;
  setActiveScreen: (screen: Screen) => void;
  setSelectedProjectId: (projectId: string) => void;
};

export const useUiStore = create<UiState>((set) => ({
  activeScreen: "projects",
  selectedProjectId: "project-api",
  setActiveScreen: (activeScreen) => set({ activeScreen }),
  setSelectedProjectId: (selectedProjectId) => set({ selectedProjectId }),
}));
