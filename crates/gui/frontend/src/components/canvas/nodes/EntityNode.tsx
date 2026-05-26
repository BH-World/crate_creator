import { Handle, Position, type NodeProps } from "@xyflow/react";
import type { DomainEntity } from "../../../types/graph";
import { useGraphStore } from "../../../store/graph";

export function EntityNode({ data, selected }: NodeProps) {
  const entity = data as DomainEntity;
  const removeEntity = useGraphStore((s) => s.removeEntity);
  const errors = useGraphStore((s) => s.validationErrors);
  const hasError = errors.some((e) => e.includes(entity.name));

  return (
    <div
      className={`relative rounded-lg border-2 bg-white shadow-md w-48 ${
        selected ? "border-entity" : "border-entity/50"
      } ${hasError ? "ring-2 ring-red-500" : ""}`}
    >
      <Handle type="target" position={Position.Left} id="storage-in" />
      <Handle type="source" position={Position.Bottom} id="storage-out" />
      <div className="flex items-center justify-between px-3 py-2 rounded-t-lg bg-entity/10 border-b border-entity/30">
        <span className="text-xs font-bold text-entity uppercase tracking-wide">Entity</span>
        <button
          className="text-gray-400 hover:text-red-500 text-sm leading-none"
          onClick={() => {
            if (confirm(`Remove entity "${entity.name}"?`)) removeEntity(entity.name);
          }}
        >
          ×
        </button>
      </div>
      <div className="px-3 py-2">
        <p className="font-semibold text-sm text-gray-800 mb-1">{entity.name}</p>
        <ul className="text-xs text-gray-500 space-y-0.5">
          {Object.entries(entity.fields).map(([k, v]) => (
            <li key={k}>
              <span className="text-gray-700">{k}</span>
              <span className="text-gray-400">: {v}</span>
            </li>
          ))}
        </ul>
      </div>
      <Handle type="source" position={Position.Right} id="route-out" />
    </div>
  );
}
