import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface CatalogEntry {
  id: string;
  name: string;
  approx_size_mb: number;
  installed: boolean;
  description: string;
}

export interface PullProgress {
  artifact_id: string;
  downloaded_bytes: number;
  total_bytes: number;
}

export interface LoadedModel {
  tier_id: string;
}

export interface GenerateSummary {
  tier_id: string;
  routed_pod?: string | null;
  text: string;
}

export const nioDesktop = {
  init: (devicePref: "auto" | "gpu" | "cpu" = "auto") =>
    invoke<void>("nio_init", { devicePref }),
  catalog: () => invoke<CatalogEntry[]>("nio_catalog"),
  pull: (id: string) => invoke<void>("nio_pull", { id }),
  load: (tier: string, lora?: string) =>
    invoke<LoadedModel>("nio_load", { tier, lora: lora ?? null }),
  unload: () => invoke<void>("nio_unload"),
  generate: (prompt: string, maxTokens = 512) =>
    invoke<GenerateSummary>("nio_generate", {
      prompt,
      opts: { max_tokens: maxTokens, temperature: 0.2, top_p: 0.9, verify: false, use_memory: true, lora: null },
    }),
  onPullProgress: (cb: (p: PullProgress) => void) =>
    listen<PullProgress>("nio-pull-progress", (e) => cb(e.payload)),
  onToken: (cb: (tok: string) => void) =>
    listen<string>("nio-token", (e) => cb(e.payload)),
};
