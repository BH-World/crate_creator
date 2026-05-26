import type { Edge, Node } from "@xyflow/react";
import type {
  ApplicationUseCase,
  CrateGraph,
  DomainEntity,
  HttpRoute,
  PsqlEntity,
  PsqlStorage,
  UseCaseCall,
  UserPermission,
} from "../types/graph";

const COL_X = [0, 320, 640, 960];
const ROW_H = 170;

/**
 * Converts a CrateGraph into React Flow nodes + edges.
 * savedPositions: positions the user has dragged nodes to; they override auto-layout.
 * This is the single source of truth for what React Flow renders.
 */
export function graphToFlow(
  graph: CrateGraph,
  savedPositions: Record<string, { x: number; y: number }> = {},
): { nodes: Node[]; edges: Edge[] } {
  const nodes: Node[] = [];
  const edges: Edge[] = [];

  const domainEntities: DomainEntity[] = graph.domains.flatMap((d) => d.entities);
  const entityNames = new Set(domainEntities.map((e) => e.name));

  const psqlEntities: PsqlEntity[] = graph.infrastructures
    .flatMap((i) => i.storages)
    .filter((s): s is { Psql: PsqlStorage } => "Psql" in s)
    .flatMap((s) => s.Psql.entities);

  const useCases: ApplicationUseCase[] = graph.applications.flatMap((a) => a.use_cases);

  const routes: HttpRoute[] = graph.adapters.flatMap((a) =>
    "Http" in a.adapter_type ? a.adapter_type.Http.routes : []
  );

  const pos = (id: string, col: number, row: number) =>
    savedPositions[id] ?? { x: COL_X[col], y: row * ROW_H };

  // ── Col 0 : StorageNode ────────────────────────────────────────────────────
  psqlEntities.forEach((entity, idx) => {
    const id = `storage-${entity.name}`;
    nodes.push({ id, type: "storageNode", position: pos(id, 0, idx), data: entity });
  });

  // ── Col 1 : EntityNode ─────────────────────────────────────────────────────
  domainEntities.forEach((entity, idx) => {
    const id = `entity-${entity.name}`;
    nodes.push({ id, type: "entityNode", position: pos(id, 1, idx), data: entity });

    if (psqlEntities.some((pe) => pe.name === entity.name)) {
      edges.push({
        id: `e-entity-storage-${entity.name}`,
        source: id,
        target: `storage-${entity.name}`,
        type: "storageEdge",
      });
    }
  });

  // ── Col 2 : UseCaseNode ────────────────────────────────────────────────────
  useCases.forEach((uc, idx) => {
    const id = `usecase-${uc.name}`;
    nodes.push({ id, type: "useCaseNode", position: pos(id, 2, idx), data: uc });

    // Storage needs → entity
    uc.needs
      .filter((n): n is { Storage: string } => "Storage" in n)
      .forEach((n) => {
        edges.push({
          id: `e-uc-storage-${uc.name}-${n.Storage}`,
          source: id,
          target: `entity-${n.Storage}`,
          type: "storageEdge",
          sourceHandle: "storage-out",
          targetHandle: "storage-in",
        });
      });

    // Permission needs → entity (only if the target entity exists)
    uc.needs
      .filter((n): n is { Permission: UserPermission } => "Permission" in n)
      .forEach((n) => {
        if (entityNames.has(n.Permission.target)) {
          edges.push({
            id: `e-uc-perm-${uc.name}-${n.Permission.target}`,
            source: id,
            target: `entity-${n.Permission.target}`,
            type: "permissionEdge",
            sourceHandle: "permission-out",
            targetHandle: "storage-in",
          });
        }
      });
  });

  // ── Col 3 : RouteNode ──────────────────────────────────────────────────────
  routes.forEach((route, idx) => {
    const id = `route-${route.name}`;
    nodes.push({ id, type: "routeNode", position: pos(id, 3, idx), data: route });

    route.needs
      .filter((n): n is { UseCase: UseCaseCall } => "UseCase" in n)
      .filter((n) => n.UseCase.name !== "")
      .forEach((n) => {
        edges.push({
          id: `e-route-uc-${route.name}-${n.UseCase.name}`,
          source: id,
          target: `usecase-${n.UseCase.name}`,
          type: "routeEdge",
          sourceHandle: "usecase-out",
          targetHandle: "route-in",
        });
      });
  });

  return { nodes, edges };
}
