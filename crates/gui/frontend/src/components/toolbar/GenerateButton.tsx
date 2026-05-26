import { useState } from "react";
import { useGraphStore } from "../../store/graph";
import { ipc } from "../../types/ipc";
import type { GenerateSummary } from "../../types/graph";

export function StatusBar() {
  const errors = useGraphStore((s) => s.validationErrors);
  const valid = errors.length === 0;

  return (
    <footer className="flex items-center justify-between px-4 py-1.5 bg-white border-t border-gray-200 text-xs">
      <div className="flex items-center gap-2">
        {valid ? (
          <span className="text-green-600 font-medium">● Valid</span>
        ) : (
          <span className="text-yellow-600 font-medium">⚠ {errors.length} error{errors.length !== 1 ? "s" : ""}</span>
        )}
        {!valid && (
          <span className="text-gray-500 truncate max-w-md">{errors[0]}</span>
        )}
      </div>
      <GenerateButton />
    </footer>
  );
}

function GenerateButton() {
  const [open, setOpen] = useState(false);
  const [aiEnabled, setAiEnabled] = useState(false);
  const [outputDir, setOutputDir] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<GenerateSummary | null>(null);
  const [error, setError] = useState<string | null>(null);
  const syncToBackend = useGraphStore((s) => s.syncToBackend);

  const pickDir = async () => {
    const dir = await ipc.pickOutputDir();
    if (dir) setOutputDir(dir);
  };

  const generate = async () => {
    if (!outputDir) return;
    setLoading(true);
    setError(null);
    try {
      await syncToBackend();
      const summary = await ipc.generateCrate(outputDir, aiEnabled);
      setResult(summary);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <button
        onClick={() => { setOpen(true); setResult(null); setError(null); }}
        className="bg-blue-600 hover:bg-blue-700 text-white text-xs font-semibold px-3 py-1 rounded"
      >
        Generate →
      </button>

      {open && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50">
          <div className="bg-white rounded-xl shadow-2xl w-96 p-6 space-y-4">
            <h2 className="font-bold text-gray-800 text-lg">Generate Crate</h2>

            <div>
              <label className="text-xs text-gray-600 block mb-1">Output directory</label>
              <div className="flex gap-2">
                <input
                  readOnly
                  value={outputDir ?? ""}
                  placeholder="Choose a folder…"
                  className="flex-1 border rounded px-2 py-1 text-sm bg-gray-50"
                />
                <button onClick={pickDir} className="btn-sm">Browse</button>
              </div>
            </div>

            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={aiEnabled}
                onChange={(e) => setAiEnabled(e.target.checked)}
              />
              Enable AI generation
            </label>

            {loading && (
              <div className="w-full h-1.5 bg-gray-200 rounded overflow-hidden">
                <div className="h-full bg-blue-500 animate-pulse w-full" />
              </div>
            )}

            {result && (
              <div className="bg-green-50 border border-green-200 rounded p-3 text-xs space-y-1">
                <p className="font-semibold text-green-700">Generated successfully</p>
                <p>Files: {result.files_created}</p>
                <p className="font-mono text-gray-600 break-all">{result.output_path}</p>
                {result.warnings.map((w, i) => (
                  <p key={i} className="text-yellow-600">⚠ {w}</p>
                ))}
              </div>
            )}

            {error && (
              <p className="text-red-600 text-xs bg-red-50 border border-red-200 rounded p-2">{error}</p>
            )}

            <div className="flex justify-end gap-2 pt-2">
              <button onClick={() => setOpen(false)} className="btn-sm">Cancel</button>
              <button
                onClick={generate}
                disabled={!outputDir || loading}
                className="bg-blue-600 hover:bg-blue-700 disabled:opacity-40 text-white text-sm font-semibold px-4 py-1.5 rounded"
              >
                {loading ? "Generating…" : "Generate"}
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
