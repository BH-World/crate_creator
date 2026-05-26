import { invoke } from "@tauri-apps/api/core";
import type { CrateGraph, GenerateSummary } from "./graph";

export const ipc = {
  parseJson: (json: string) =>
    invoke<CrateGraph>("parse_json", { json }),

  exportJson: () =>
    invoke<string>("export_json"),

  validateGraph: () =>
    invoke<void>("validate_graph"),

  syncGraph: (graph: CrateGraph) =>
    invoke<void>("sync_graph", { graph }),

  generateCrate: (output: string, aiEnabled: boolean) =>
    invoke<GenerateSummary>("generate_crate_cmd", { output, aiEnabled }),

  pickOutputDir: () =>
    invoke<string | null>("pick_output_dir"),
};
