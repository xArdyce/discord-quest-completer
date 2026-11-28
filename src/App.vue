<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import GameList from "./components/GameList.vue";
import { useQuestApp } from "./composables/useQuestApp";

const app = useQuestApp();

onMounted(async () => {
  await app.initRpcListener();
  await app.loadDetectableGames();
});

onUnmounted(() => {
  app.cleanupRpcListener();
});
</script>

<template>
  <main class="shell">
    <header class="topbar">
      <div>
        <h1>Discord Quest Completer</h1>
        <p class="subtitle">Clean Windows Runner &amp; RPC Controller</p>
      </div>
      <div class="actions-row">
        <span class="badge" :class="{ online: app.rpcConnected.value }">
          {{
            app.rpcConnected.value
              ? `RPC Connected (${app.rpcUser.value ?? "active"})`
              : "RPC Disconnected"
          }}
        </span>
        <button type="button" :disabled="app.loadingGames.value" @click="app.loadDetectableGames">
          Refresh List
        </button>
      </div>
    </header>

    <section class="grid">
      <div class="panel">
        <label class="field-label" for="search">Search Detectable Games</label>
        <input
          id="search"
          v-model="app.searchQuery.value"
          type="text"
          placeholder="Search by game name, ID, or .exe..."
        />
        <GameList
          :games="app.filteredGames.value"
          :selected-id="app.selectedGame.value?.id ?? null"
          :loading="app.loadingGames.value"
          @select="app.selectGame"
        />
      </div>

      <div class="right-col">
        <div class="panel">
          <h2>Dummy Executable Runner</h2>
          <div v-if="app.selectedGame.value" class="selected-banner">
            <strong>{{ app.selectedGame.value.name }}</strong>
            <span>App ID: {{ app.selectedGame.value.id }}</span>
          </div>

          <label class="field-label" for="exe-name">Executable Name</label>
          <input id="exe-name" v-model="app.selectedExe.value" type="text" placeholder="game.exe" />

          <label class="field-label" for="subpath">Optional Subfolder (inside AppLocalData/games/&lt;id&gt;)</label>
          <input
            id="subpath"
            v-model="app.customSubpath.value"
            type="text"
            placeholder="e.g. Binaries/Win64"
          />

          <label class="checkbox-row">
            <input v-model="app.startHidden.value" type="checkbox" />
            <span>Start runner window hidden (--tray)</span>
          </label>

          <div class="btn-group">
            <button type="button" :disabled="app.busyAction.value" @click="app.createFakeGame">
              1. Create Fake Game
            </button>
            <button type="button" :disabled="app.busyAction.value" @click="app.startFakeGame">
              2. Start Process
            </button>
            <button type="button" class="danger" :disabled="app.busyAction.value" @click="app.stopFakeGame">
              Stop Process
            </button>
          </div>
        </div>

        <div class="panel">
          <h2>Discord Rich Presence</h2>
          <div class="two-col">
            <div>
              <label class="field-label" for="rpc-details">Details</label>
              <input id="rpc-details" v-model="app.rpcDetails.value" type="text" />
            </div>
            <div>
              <label class="field-label" for="rpc-state">State</label>
              <input id="rpc-state" v-model="app.rpcState.value" type="text" />
            </div>
          </div>

          <div class="two-col">
            <div>
              <label class="field-label" for="rpc-img-key">Large Image Key</label>
              <input id="rpc-img-key" v-model="app.rpcLargeImageKey.value" type="text" />
            </div>
            <div>
              <label class="field-label" for="rpc-kind">Activity Type</label>
              <select id="rpc-kind" v-model.number="app.rpcActivityKind.value">
                <option :value="0">Playing</option>
                <option :value="2">Listening</option>
                <option :value="3">Watching</option>
                <option :value="5">Competing</option>
              </select>
            </div>
          </div>

          <div class="btn-group">
            <button type="button" :disabled="app.busyAction.value" @click="app.connectRpc">
              Connect RPC
            </button>
            <button type="button" class="secondary" :disabled="app.busyAction.value" @click="app.disconnectRpc">
              Disconnect RPC
            </button>
          </div>
        </div>
      </div>
    </section>

    <section class="panel logs-panel">
      <div class="logs-header">
        <h2>Activity Log</h2>
        <button type="button" class="secondary small" @click="app.clearLogs">Clear</button>
      </div>
      <div class="logs-list">
        <div v-for="entry in app.logs.value" :key="entry.id" class="log-line" :class="entry.level">
          <span class="log-time">[{{ entry.time }}]</span>
          <span>{{ entry.message }}</span>
        </div>
      </div>
    </section>
  </main>
</template>

<style scoped>
:global(body) {
  margin: 0;
  font-family: Inter, system-ui, -apple-system, sans-serif;
  background: #0f1016;
  color: #f3f4f6;
}

.shell {
  max-width: 1180px;
  margin: 0 auto;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.topbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

h1 {
  margin: 0;
  font-size: 1.4rem;
}

h2 {
  margin: 0 0 12px;
  font-size: 1rem;
}

.subtitle {
  margin: 2px 0 0;
  color: #9ca3af;
  font-size: 0.85rem;
}

.actions-row,
.btn-group {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}

.badge {
  padding: 6px 10px;
  border-radius: 999px;
  font-size: 0.8rem;
  background: #272936;
  color: #d1d5db;
}

.badge.online {
  background: #14532d;
  color: #86efac;
}

.grid {
  display: grid;
  grid-template-columns: 360px 1fr;
  gap: 16px;
}

@media (max-width: 860px) {
  .grid {
    grid-template-columns: 1fr;
  }
}

.right-col {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.panel {
  background: #15161e;
  border: 1px solid #262835;
  border-radius: 12px;
  padding: 14px;
}

.field-label {
  display: block;
  font-size: 0.8rem;
  color: #cbd5e1;
  margin: 10px 0 5px;
}

.field-label:first-child {
  margin-top: 0;
}

input,
select {
  width: 100%;
  box-sizing: border-box;
  padding: 8px 10px;
  border-radius: 8px;
  border: 1px solid #2f3242;
  background: #0e0f14;
  color: #f9fafb;
  font-size: 0.88rem;
  margin-bottom: 8px;
}

.two-col {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
}

.checkbox-row {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 0.85rem;
  color: #d1d5db;
  margin: 6px 0 12px;
}

.checkbox-row input {
  width: auto;
  margin: 0;
}

.selected-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 10px;
  border-radius: 8px;
  background: #1d1f2d;
  font-size: 0.85rem;
  margin-bottom: 8px;
}

button {
  padding: 8px 14px;
  border-radius: 8px;
  border: 1px solid #6d28d9;
  background: #7c3aed;
  color: #fff;
  font-weight: 600;
  font-size: 0.85rem;
  cursor: pointer;
}

button:hover:not(:disabled) {
  background: #6d28d9;
}

button:disabled {
  opacity: 0.55;
  cursor: not-allowed;
}

button.secondary {
  background: #232532;
  border-color: #36394c;
}

button.danger {
  background: #991b1b;
  border-color: #b91c1c;
}

button.small {
  padding: 4px 10px;
  font-size: 0.78rem;
}

.logs-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
}

.logs-list {
  max-height: 170px;
  overflow-y: auto;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 0.8rem;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.log-time {
  color: #6b7280;
  margin-right: 6px;
}

.log-line.success {
  color: #86efac;
}

.log-line.warn {
  color: #fde047;
}

.log-line.error {
  color: #fca5a5;
}
</style>