<script setup lang="ts">
import type { DetectableGame } from "../types";

defineProps<{
  games: DetectableGame[];
  selectedId: string | null;
  loading: boolean;
}>();

const emit = defineEmits<{
  (e: "select", game: DetectableGame): void;
}>();
</script>

<template>
  <div class="game-list">
    <div v-if="loading" class="empty">Loading games...</div>
    <div v-else-if="games.length === 0" class="empty">No matching games</div>
    <button
      v-for="game in games"
      :key="game.id"
      type="button"
      class="game-item"
      :class="{ active: game.id === selectedId }"
      @click="emit('select', game)"
    >
      <div class="game-name">{{ game.name }}</div>
      <div class="game-meta">
        <span>ID: {{ game.id }}</span>
        <span>{{ game.executables?.length ?? 0 }} exe</span>
      </div>
    </button>
  </div>
</template>

<style scoped>
.game-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 440px;
  overflow-y: auto;
}

.game-item {
  text-align: left;
  padding: 10px 12px;
  border-radius: 8px;
  border: 1px solid #2b2d38;
  background: #171820;
  color: #f3f4f6;
  cursor: pointer;
  transition: border-color 0.15s, background 0.15s;
}

.game-item:hover {
  border-color: #4f46e5;
  background: #1d1f2a;
}

.game-item.active {
  border-color: #7c3aed;
  background: #241b38;
}

.game-name {
  font-weight: 600;
  font-size: 0.92rem;
}

.game-meta {
  display: flex;
  justify-content: space-between;
  font-size: 0.76rem;
  color: #9ca3af;
  margin-top: 4px;
}

.empty {
  padding: 24px;
  text-align: center;
  color: #9ca3af;
  font-size: 0.9rem;
}
</style>