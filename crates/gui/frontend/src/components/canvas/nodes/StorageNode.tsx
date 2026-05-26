import { Handle, Position, type NodeProps } from "@xyflow/react";
import type { PsqlEntity } from "../../../types/graph";
import { useGraphStore } from "../../../store/graph";

export function StorageNode({ data, selected }: NodeProps) {
  const entity = data as PsqlEntity;
  const removeStorageEntity = useGraphStore((s) => s.removeStorageEntity);
  const errors = useGraphStore((s) => s.validationErrors);
  const hasError = errors.some((e) => e.includes(entity.name));

  return (
    <div
      className={`relative rounded-lg border-2 bg-white shadow-md w-48 ${
        selected ? "border-storage" : "border-storage/50"
      } ${hasError ? "ring-2 ring-red-500" : ""}`}
    >
      <Handle type="target" position={Position.Left} id="storage-in" />
      <Handle type="source" position={Position.Right} id="storage-out" />
      <div className="flex items-center justify-between px-3 py-2 rounded-t-lg bg-storage/10 border-b border-storage/30">
        <span className="text-xs font-bold text-storage uppercase tracking-wide">PSQL</span>
        <button
          className="text-gray-400 hover:text-red-500 text-sm leading-none"
          onClick={() => {
            if (confirm(`Remove storage entity "${entity.name}"?`)) removeStorageEntity(entity.name);
          }}
        >
          ×
        </button>
      </div>
      <div className="px-3 py-2">
        <p className="font-semibold text-sm text-gray-800 mb-1">{entity.name}</p>
        <ul className="text-xs text-gray-500 space-y-0.5">
          {entity.fields.map(([k, v]) => (
            <li key={k}>
              <span className="text-gray-700">{k}</span>
              <span className="text-gray-400">: {v}</span>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}
