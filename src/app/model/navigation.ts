import {
  Activity,
  FolderTree,
  Import,
  Play,
  Server as ServerIcon,
  Settings,
  TerminalSquare,
} from "lucide-react";

export const navItems = [
  { id: "projects", label: "Projects", icon: Activity },
  { id: "servers", label: "Servers", icon: ServerIcon },
  { id: "files", label: "Files", icon: FolderTree },
  { id: "terminal", label: "Terminal", icon: TerminalSquare },
  { id: "presets", label: "Presets", icon: Play },
  { id: "imports", label: "Import", icon: Import },
  { id: "settings", label: "Settings", icon: Settings },
] as const;

export type Screen = (typeof navItems)[number]["id"];

export function screenTitle(screen: string) {
  const item = navItems.find((navItem) => navItem.id === screen);

  return item?.label ?? "Projects";
}
