export interface DetectableExecutable {
  name: string;
  os?: string;
  is_launcher?: boolean;
}

export interface DetectableGame {
  id: string;
  name: string;
  executables?: DetectableExecutable[];
  icon?: string;
  aliases?: string[];
}

export interface ActivityPayload {
  app_id: string;
  details?: string;
  state?: string;
  largeImageKey?: string;
  largeImageText?: string;
  timestamp?: number;
  activity_kind?: number;
}

export interface RpcStatusPayload {
  app_id: string;
  connected: boolean;
  username?: string | null;
  error?: string | null;
}

export interface LogEntry {
  id: number;
  level: "info" | "success" | "warn" | "error";
  message: string;
  time: string;
}