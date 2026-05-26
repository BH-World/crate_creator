import { Handle, Position, type NodeProps } from "@xyflow/react";
import type { HttpRoute, UseCaseCall } from "../../../types/graph";
import { useGraphStore } from "../../../store/graph";

const METHOD_COLORS: Record<string, string> = {
  GET: "bg-green-100 text-green-800",
  POST: "bg-blue-100 text-blue-800",
  PUT: "bg-yellow-100 text-yellow-800",
  PATCH: "bg-orange-100 text-orange-800",
  DELETE: "bg-red-100 text-red-800",
};

export function RouteNode({ data, selected }: NodeProps) {
  const route = data as HttpRoute;
  const removeRoute = useGraphStore((s) => s.removeRoute);
  const routes = useGraphStore((s) =>
    s.graph.adapters[0] && "Http" in s.graph.adapters[0].adapter_type
      ? s.graph.adapters[0].adapter_type.Http.routes
      : []
  );
  const errors = useGraphStore((s) => s.validationErrors);
  const hasError = errors.some((e) => e.includes(route.name));
  const idx = routes.findIndex((r) => r.name === route.name);

  const ucNeeds = route.needs.filter((n): n is { UseCase: UseCaseCall } => "UseCase" in n);
  const hasAuth = route.needs.some((n) => "Auth" in n);

  return (
    <div
      className={`relative rounded-lg border-2 bg-white shadow-md w-52 ${
        selected ? "border-route" : "border-route/50"
      } ${hasError ? "ring-2 ring-red-500" : ""}`}
    >
      <div className="flex items-center justify-between px-3 py-2 rounded-t-lg bg-route/10 border-b border-route/30">
        <span className="text-xs font-bold text-route uppercase tracking-wide">Route</span>
        <button
          className="text-gray-400 hover:text-red-500 text-sm leading-none"
          onClick={() => {
            if (confirm(`Remove route "${route.name}"?`)) removeRoute(idx);
          }}
        >
          ×
        </button>
      </div>
      <div className="px-3 py-2 space-y-1">
        <div className="flex items-center gap-2">
          <span className={`text-xs font-bold px-1.5 py-0.5 rounded ${METHOD_COLORS[route.method] ?? ""}`}>
            {route.method}
          </span>
          <span className="text-xs font-mono text-gray-600 truncate">{route.path}</span>
        </div>
        <p className="text-xs text-gray-500 truncate">{route.name}</p>
        {ucNeeds.map((n) => (
          <p key={n.UseCase.name} className="text-xs text-blue-600 truncate">
            → {n.UseCase.name}
          </p>
        ))}
        {hasAuth && (
          <span className="inline-block text-xs bg-gray-100 text-gray-600 px-1.5 py-0.5 rounded">
            🔐 JWT
          </span>
        )}
      </div>
      <Handle type="source" position={Position.Right} id="usecase-out" />
    </div>
  );
}
