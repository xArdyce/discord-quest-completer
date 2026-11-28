import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  ActivityPayload,
  DetectableGame,
  LogEntry,
  RpcStatusPayload,
} from "../types";

export function useQuestApp() {
  const games = ref<DetectableGame[]>([]);
  const searchQuery = ref("");
  const selectedGame = ref<DetectableGame | null>(null);
  const selectedExe = ref("");
  const customSubpath = ref("");
  const startHidden = ref(false);

  const rpcDetails = ref("In game");
  const rpcState = ref("Questing");
  const rpcLargeImageKey = ref("");
  const rpcLargeImageText = ref("");
  const rpcActivityKind = ref<number>(0);

  const loadingGames = ref(false);
  const busyAction = ref(false);
  const rpcConnected = ref(false);
  const rpcUser = ref<string | null>(null);
  const logs = ref<LogEntry[]>([]);

  let nextLogId = 1;
  let unlistenRpc: UnlistenFn | null = null;

  function pushLog(level: LogEntry["level"], message: string) {
    const time = new Date().toLocaleTimeString();
    logs.value.unshift({ id: nextLogId++, level, message, time });
    if (logs.value.length > 100) {
      logs.value.pop();
    }
  }

  function clearLogs() {
    logs.value = [];
  }

  const filteredGames = computed(() => {
    const q = searchQuery.value.trim().toLowerCase();
    if (!q) return games.value.slice(0, 150);

    return games.value
      .filter((g) => {
        const nameMatch = g.name.toLowerCase().includes(q);
        const idMatch = g.id.toLowerCase().includes(q);
        const aliasMatch = (g.aliases ?? []).some((a) =>
          a.toLowerCase().includes(q)
        );
        const exeMatch = (g.executables ?? []).some((e) =>
          e.name.toLowerCase().includes(q)
        );
        return nameMatch || idMatch || aliasMatch || exeMatch;
      })
      .slice(0, 150);
  });

  function selectGame(game: DetectableGame) {
    selectedGame.value = game;
    const winExe =
      game.executables?.find((e) => !e.os || e.os.toLowerCase().includes("win")) ??
      game.executables?.[0];
    selectedExe.value =
      winExe?.name ??
      `${game.name.toLowerCase().replace(/[^a-z0-9]+/g, "_")}.exe`;
    customSubpath.value = "";
  }

  async function initRpcListener() {
    if (unlistenRpc) return;
    unlistenRpc = await listen<RpcStatusPayload>("rpc_status", (event) => {
      const payload = event.payload;
      rpcConnected.value = payload.connected;
      rpcUser.value = payload.username ?? null;

      if (payload.error) {
        pushLog("error", `RPC error (${payload.app_id}): ${payload.error}`);
      } else if (payload.connected) {
        pushLog(
          "success",
          `Connected to Discord RPC as ${payload.username ?? "user"} (App ID: ${payload.app_id})`
        );
      } else if (!payload.app_id) {
        pushLog("info", "Disconnected from Discord RPC");
      }
    });
  }

  function cleanupRpcListener() {
    if (unlistenRpc) {
      unlistenRpc();
      unlistenRpc = null;
    }
  }

  async function loadDetectableGames() {
    loadingGames.value = true;
    try {
      const raw = await invoke<string>("fetch_gamelist_from_discord");
      const parsed = JSON.parse(raw) as DetectableGame[];
      games.value = Array.isArray(parsed) ? parsed : [];
      pushLog("info", `Loaded ${games.value.length} detectable apps from Discord API`);
      if (!selectedGame.value && games.value.length > 0) {
        selectGame(games.value[0]);
      }
    } catch (err) {
      pushLog("error", `Failed to load game list: ${String(err)}`);
    } finally {
      loadingGames.value = false;
    }
  }

  function currentAppIdString(): string | null {
    if (!selectedGame.value) {
      pushLog("warn", "Select a game first");
      return null;
    }
    const id = selectedGame.value.id.trim();
    if (!/^\d+$/.test(id)) {
      pushLog("error", `Invalid app_id: ${selectedGame.value.id}`);
      return null;
    }
    return id;
  }

  async function createFakeGame() {
    const appId = currentAppIdString();
    if (!appId || !selectedGame.value) return;

    busyAction.value = true;
    try {
      const createdPath = await invoke<string>("create_fake_game", {
        path: customSubpath.value,
        executable_name: selectedExe.value,
        app_id: appId,
      });
      pushLog("success", `Created runner copy at: ${createdPath}`);
    } catch (err) {
      pushLog("error", `Create fake game failed: ${String(err)}`);
    } finally {
      busyAction.value = false;
    }
  }

  async function startFakeGame() {
    const appId = currentAppIdString();
    if (!appId || !selectedGame.value) return;

    busyAction.value = true;
    try {
      const msg = await invoke<string>("run_background_process", {
        name: selectedGame.value.name,
        path: customSubpath.value,
        executable_name: selectedExe.value,
        app_id: appId,
        start_hidden: startHidden.value,
      });
      pushLog("success", msg);
    } catch (err) {
      pushLog("error", `Start process failed: ${String(err)}`);
    } finally {
      busyAction.value = false;
    }
  }

  async function stopFakeGame() {
    if (!selectedExe.value.trim()) {
      pushLog("warn", "Enter an executable name to stop");
      return;
    }

    busyAction.value = true;
    try {
      const msg = await invoke<string>("stop_process", {
        executable_name: selectedExe.value.trim(),
      });
      pushLog("info", msg);
    } catch (err) {
      pushLog("warn", `Stop process: ${String(err)}`);
    } finally {
      busyAction.value = false;
    }
  }

  async function connectRpc() {
    if (!selectedGame.value) {
      pushLog("warn", "Select a game first");
      return;
    }

    const payload: ActivityPayload = {
      app_id: selectedGame.value.id,
      details: rpcDetails.value.trim() || undefined,
      state: rpcState.value.trim() || undefined,
      largeImageKey: rpcLargeImageKey.value.trim() || undefined,
      largeImageText: rpcLargeImageText.value.trim() || undefined,
      timestamp: Math.floor(Date.now() / 1000),
      activity_kind: rpcActivityKind.value,
    };

    busyAction.value = true;
    try {
      await invoke("connect_discord_rpc", {
        activity_json: JSON.stringify(payload),
      });
    } catch (err) {
      pushLog("error", `RPC connect failed: ${String(err)}`);
    } finally {
      busyAction.value = false;
    }
  }

  async function disconnectRpc() {
    busyAction.value = true;
    try {
      await invoke("disconnect_discord_rpc");
    } catch (err) {
      pushLog("error", `RPC disconnect failed: ${String(err)}`);
    } finally {
      busyAction.value = false;
    }
  }

  return {
    games,
    searchQuery,
    selectedGame,
    selectedExe,
    customSubpath,
    startHidden,
    rpcDetails,
    rpcState,
    rpcLargeImageKey,
    rpcLargeImageText,
    rpcActivityKind,
    loadingGames,
    busyAction,
    rpcConnected,
    rpcUser,
    filteredGames,
    logs,
    selectGame,
    initRpcListener,
    cleanupRpcListener,
    loadDetectableGames,
    createFakeGame,
    startFakeGame,
    stopFakeGame,
    connectRpc,
    disconnectRpc,
    clearLogs,
  };
}