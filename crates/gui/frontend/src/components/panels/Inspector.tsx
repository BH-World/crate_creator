import type { PsqlEntity } from "../../types/graph";
import { useGraphStore } from "../../store/graph";
import { EntityForm } from "./forms/EntityForm";
import { RouteForm } from "./forms/RouteForm";
import { StorageForm } from "./forms/StorageForm";
import { UseCaseForm } from "./forms/UseCaseForm";

interface InspectorProps {
  selectedNodeId: string | null;
}

export function Inspector({ selectedNodeId }: InspectorProps) {
  const graph = useGraphStore((s) => s.graph);

  let content: React.ReactNode = null;

  if (selectedNodeId) {
    if (selectedNodeId.startsWith("entity-")) {
      const name = selectedNodeId.slice("entity-".length);
      const entity = graph.domains[0]?.entities.find((e) => e.name === name);
      if (entity) content = <EntityForm entity={entity} />;
    } else if (selectedNodeId.startsWith("usecase-")) {
      const name = selectedNodeId.slice("usecase-".length);
      const uc = graph.applications[0]?.use_cases.find((u) => u.name === name);
      if (uc) content = <UseCaseForm useCase={uc} />;
    } else if (selectedNodeId.startsWith("route-")) {
      const name = selectedNodeId.slice("route-".length);
      const adapter = graph.adapters[0];
      if (adapter && "Http" in adapter.adapter_type) {
        const idx = adapter.adapter_type.Http.routes.findIndex((r) => r.name === name);
        if (idx !== -1)
          content = <RouteForm route={adapter.adapter_type.Http.routes[idx]} index={idx} />;
      }
    } else if (selectedNodeId.startsWith("storage-")) {
      const name = selectedNodeId.slice("storage-".length);
      const psqlStorages = graph.infrastructures
        .flatMap((i) => i.storages)
        .filter((s): s is { Psql: { entities: PsqlEntity[] } } => "Psql" in s);
      for (const st of psqlStorages) {
        const entity = st.Psql.entities.find((e) => e.name === name);
        if (entity) {
          content = <StorageForm entity={entity} />;
          break;
        }
      }
    }
  }

  return (
    <aside className="w-80 border-l border-gray-200 bg-gray-50 overflow-y-auto">
      {selectedNodeId && content ? (
        <div className="p-3">{content}</div>
      ) : (
        <div className="flex items-center justify-center h-full text-gray-400 text-sm">
          Select a node to inspect
        </div>
      )}
    </aside>
  );
}
