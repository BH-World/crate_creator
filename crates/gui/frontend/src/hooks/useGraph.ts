import type { Edge, Node } from "@xyflow/react";
import type {
  ApplicationUseCase,
  CrateGraph,
  DomainEntity,
  HttpRoute,
  PsqlEntity,
  PsqlStorage,
  UseCaseCall,
} from "../types/graph";

const COL_X = [0, 320, 640, 960];
const ROW_H = 170;

export function graphToFlow(graph: CrateGraph): { nodes: Node[]; edges: Edge[] } {
  const nodes: Node[] = [];
  const edges: Edge[] = [];

  const domainEntities: DomainEntity[] = graph.domains.flatMap((d) => d.entities);

  const psqlEntities: PsqlEntity[] = graph.infrastructures
    .flatMap((i) => i.storages)
    .filter((s): s is { Psql: PsqlStorage } => "Psql" in s)
    .flatMap((s) => s.Psql.entities);

  const useCases: ApplicationUseCase[] = graph.applications.flatMap((a) => a.use_cases);

  const routes: HttpRoute[] = graph.adapters.flatMap((a) =>
    "Http" in a.adapter_type ? a.adapter_type.Http.routes : []
  );

  // Col 0 — StorageNode
  psqlEntities.forEach((entity, idx) => {
    nodes.push({
      id: `storage-${entity.name}`,
      type: "storageNode",
      position: { x: COL_X[0], y: idx * ROW_H },
      data: entity,
    });
  });

  // Col 1 — EntityNode
  domainEntities.forEach((entity, idx) => {
    nodes.push({
      id: `entity-${entity.name}`,
      type: "entityNode",
      position: { x: COL_X[1], y: idx * ROW_H },
      data: entity,
    });
    if (psqlEntities.some((pe) => pe.name === entity.name)) {
      edges.push({
        id: `e-entity-storage-${entity.name}`,
        source: `entity-${entity.name}`,
        target: `storage-${entity.name}`,
        type: "storageEdge",
      });
    }
  });

  // Col 2 — UseCaseNode
  useCases.forEach((uc, idx) => {
    nodes.push({
      id: `usecase-${uc.name}`,
      type: "useCaseNode",
      position: { x: COL_X[2], y: idx * ROW_H },
      data: uc,
    });
    uc.needs
      .filter((n): n is { Storage: string } => "Storage" in n)
      .forEach((n) => {
        edges.push({
          id: `e-uc-entity-${uc.name}-${n.Storage}`,
          source: `usecase-${uc.name}`,
          target: `entity-${n.Storage}`,
          type: "storageEdge",
          sourceHandle: "storage-out",
          targetHandle: "storage-in",
        });
      });
  });

  // Col 3 — RouteNode
  routes.forEach((route, idx) => {
    nodes.push({
      id: `route-${route.name}`,
      type: "routeNode",
      position: { x: COL_X[3], y: idx * ROW_H },
      data: route,
    });
    route.needs
      .filter((n): n is { UseCase: UseCaseCall } => "UseCase" in n)
      .forEach((n) => {
        edges.push({
          id: `e-route-uc-${route.name}-${n.UseCase.name}`,
          source: `route-${route.name}`,
          target: `usecase-${n.UseCase.name}`,
          type: "routeEdge",
          sourceHandle: "usecase-out",
          targetHandle: "route-in",
        });
      });
  });

  return { nodes, edges };
}
