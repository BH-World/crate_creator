import { useRef } from "react";
import { useGraphStore } from "../../store/graph";

export function Toolbar() {
  const graph = useGraphStore((s) => s.graph);
  const isDirty = useGraphStore((s) => s.isDirty);
  const importJson = useGraphStore((s) => s.importJson);
  const exportJson = useGraphStore((s) => s.exportJson);
  const fileRef = useRef<HTMLInputElement>(null);

  const handleImport = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      await importJson(text);
    } catch (err) {
      alert(`Import failed: ${JSON.stringify(err)}`);
    }
    e.target.value = "";
  };

  const handleExport = async () => {
    try {
      const json = await exportJson();
      const blob = new Blob([json], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${graph.name}.json`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (err) {
      alert(`Export failed: ${err}`);
    }
  };

  const handleUndo = () => useGraphStore.temporal.getState().undo();
  const handleRedo = () => useGraphStore.temporal.getState().redo();

  return (
    <header className="flex items-center gap-3 px-4 py-2 bg-white border-b border-gray-200 shadow-sm">
      <span className="font-bold text-gray-800 text-sm">
        {graph.name}
        {isDirty && <span className="text-gray-400 ml-1">●</span>}
      </span>

      <div className="h-4 w-px bg-gray-200 mx-1" />

      <button onClick={() => fileRef.current?.click()} className="btn-sm">
        Import JSON
      </button>
      <input ref={fileRef} type="file" accept=".json" className="hidden" onChange={handleImport} />

      <button onClick={handleExport} className="btn-sm">
        Export JSON
      </button>

      <div className="h-4 w-px bg-gray-200 mx-1" />

      <button onClick={handleUndo} className="btn-sm" title="Undo (Ctrl+Z)">
        Undo
      </button>
      <button onClick={handleRedo} className="btn-sm" title="Redo (Ctrl+Y)">
        Redo
      </button>
    </header>
  );
}
