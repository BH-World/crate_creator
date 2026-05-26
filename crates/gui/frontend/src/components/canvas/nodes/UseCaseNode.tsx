import { Handle, Position, type NodeProps } from "@xyflow/react";
import type { ApplicationUseCase } from "../../../types/graph";
import { useGraphStore } from "../../../store/graph";

export function UseCaseNode({ data, selected }: NodeProps) {
  const uc = data as ApplicationUseCase;
  const removeUseCase = useGraphStore((s) => s.removeUseCase);
  const errors = useGraphStore((s) => s.validationErrors);
  const hasError = errors.some((e) => e.includes(uc.name));

  const inputCount = Object.keys(uc.inputs).length;
  const outputCount = Object.keys(uc.outputs).length;

  return (
    <div
      className={`relative rounded-lg border-2 bg-white shadow-md w-52 ${
        selected ? "border-usecase" : "border-usecase/50"
      } ${hasError ? "ring-2 ring-red-500" : ""}`}
    >
      <Handle type="target" position={Position.Left} id="route-in" />
      <Handle type="target" position={Position.Left} id="storage-in" />
      <div className="flex items-center justify-between px-3 py-2 rounded-t-lg bg-usecase/10 border-b border-usecase/30">
        <span className="text-xs font-bold text-usecase uppercase tracking-wide">Use Case</span>
        <button
          className="text-gray-400 hover:text-red-500 text-sm leading-none"
          onClick={() => {
            if (confirm(`Remove use case "${uc.name}"?`)) removeUseCase(uc.name);
          }}
        >
          ×
        </button>
      </div>
      <div className="px-3 py-2 space-y-1">
        <p className="font-semibold text-sm text-gray-800">{uc.name}</p>
        <div className="flex gap-2 text-xs">
          <span className="bg-blue-100 text-blue-700 px-1.5 py-0.5 rounded">
            in: {inputCount}
          </span>
          <span className="bg-green-100 text-green-700 px-1.5 py-0.5 rounded">
            out: {outputCount}
          </span>
        </div>
        {uc.errors.length > 0 && (
          <p className="text-xs text-red-500">{uc.errors.join(", ")}</p>
        )}
        {uc.ia && (
          <span className="inline-block text-xs bg-purple-100 text-purple-700 px-1.5 py-0.5 rounded">
            🤖 AI
          </span>
        )}
      </div>
      <Handle type="source" position={Position.Right} id="storage-out" />
      <Handle type="source" position={Position.Bottom} id="permission-out" />
    </div>
  );
}
