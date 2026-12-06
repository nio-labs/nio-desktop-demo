<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { nioDesktop, type CatalogEntry, type PullProgress } from "./nioDesktop";

interface ChatMsg {
  id: number;
  role: "user" | "assistant";
  content: string;
}

const catalog = ref<CatalogEntry[]>([]);
const selectedTier = ref("orca-mini");
const loadedTier = ref<string | null>(null);
const statusText = ref("Initializing native SDK...");
const errorText = ref<string | null>(null);
const pullProgress = ref<PullProgress | null>(null);
const isBusy = ref(false);
const input = ref("");
const messages = ref<ChatMsg[]>([]);

let unlistenPull: (() => void) | null = null;
let unlistenToken: (() => void) | null = null;
let activeAssistantId: number | null = null;

onMounted(async () => {
  try {
    unlistenPull = await nioDesktop.onPullProgress((p) => {
      pullProgress.value = p;
    });
    unlistenToken = await nioDesktop.onToken((tok) => {
      if (activeAssistantId === null) return;
      const msg = messages.value.find((m) => m.id === activeAssistantId);
      if (msg) msg.content += tok;
    });
    await nioDesktop.init("auto");
    catalog.value = await nioDesktop.catalog();
    statusText.value = "Ready (Native Rust nioxs-sdk)";
  } catch (err) {
    errorText.value = err instanceof Error ? err.message : String(err);
    statusText.value = "Error";
  }
});

onUnmounted(() => {
  unlistenPull?.();
  unlistenToken?.();
});

async function loadSelected() {
  if (isBusy.value) return;
  isBusy.value = true;
  errorText.value = null;
  try {
    statusText.value = `Pulling ${selectedTier.value}...`;
    await nioDesktop.pull(selectedTier.value);
    pullProgress.value = null;
    statusText.value = `Loading ${selectedTier.value}...`;
    const loaded = await nioDesktop.load(selectedTier.value);
    loadedTier.value = loaded.tier_id;
    catalog.value = await nioDesktop.catalog();
    statusText.value = `Loaded ${loaded.tier_id} natively`;
  } catch (err) {
    errorText.value = err instanceof Error ? err.message : String(err);
    statusText.value = "Error";
  } finally {
    isBusy.value = false;
    pullProgress.value = null;
  }
}

async function unloadModel() {
  await nioDesktop.unload();
  loadedTier.value = null;
  statusText.value = "Unloaded";
}

async function sendPrompt() {
  const prompt = input.value.trim();
  if (!prompt || isBusy.value || !loadedTier.value) return;
  input.value = "";
  isBusy.value = true;
  errorText.value = null;

  messages.value.push({ id: Date.now(), role: "user", content: prompt });
  const aId = Date.now() + 1;
  activeAssistantId = aId;
  messages.value.push({ id: aId, role: "assistant", content: "" });

  try {
    statusText.value = "Generating...";
    const res = await nioDesktop.generate(prompt);
    const msg = messages.value.find((m) => m.id === aId);
    if (msg && !msg.content) msg.content = res.text;
    statusText.value = `Ready (${res.routed_pod ?? res.tier_id})`;
  } catch (err) {
    errorText.value = err instanceof Error ? err.message : String(err);
    statusText.value = "Error";
  } finally {
    activeAssistantId = null;
    isBusy.value = false;
  }
}
</script>

<template>
  <main style="max-width: 780px; margin: 2rem auto; font-family: system-ui, sans-serif; padding: 0 1rem">
    <h1>Nio Desktop Demo (Tauri v2)</h1>
    <p style="color: #555">Status: <strong>{{ statusText }}</strong></p>

    <div v-if="errorText" style="padding: 0.75rem; background: #fee; color: #900; border-radius: 6px; margin-bottom: 1rem">
      {{ errorText }}
    </div>

    <div style="display: flex; gap: 0.5rem; margin-bottom: 1rem">
      <select v-model="selectedTier" :disabled="isBusy">
        <option v-for="m in catalog" :key="m.id" :value="m.id">
          {{ m.name }} ({{ m.approx_size_mb }} MB){{ m.installed ? " ✓" : "" }}
        </option>
      </select>
      <button :disabled="isBusy" @click="loadSelected">Load</button>
      <button v-if="loadedTier" :disabled="isBusy" @click="unloadModel">Unload</button>
    </div>

    <div v-if="pullProgress" style="margin-bottom: 1rem">
      Downloading {{ pullProgress.artifact_id }}:
      {{ pullProgress.total_bytes > 0 ? Math.round((pullProgress.downloaded_bytes / pullProgress.total_bytes) * 100) + "%" : "..." }}
    </div>

    <div style="border: 1px solid #ddd; border-radius: 8px; padding: 1rem; min-height: 280px; margin-bottom: 1rem">
      <p v-if="messages.length === 0" style="color: #888">Load a model above, then send a prompt.</p>
      <div v-for="m in messages" :key="m.id" style="margin-bottom: 0.75rem">
        <strong>{{ m.role === "user" ? "You" : "Nio" }}:</strong>
        <span style="white-space: pre-wrap"> {{ m.content || "..." }}</span>
      </div>
    </div>

    <form style="display: flex; gap: 0.5rem" @submit.prevent="sendPrompt">
      <input
        v-model="input"
        :disabled="!loadedTier || isBusy"
        :placeholder="loadedTier ? 'Ask anything...' : 'Load a model first'"
        style="flex: 1; padding: 0.5rem"
      />
      <button type="submit" :disabled="!loadedTier || isBusy || !input.trim()">Send</button>
    </form>
  </main>
</template>
