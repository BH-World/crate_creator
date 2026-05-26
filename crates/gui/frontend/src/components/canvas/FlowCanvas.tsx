import {
  Background,
  BackgroundVariant,
  Controls,
  MiniMap,
  ReactFlow,
  useEdgesState,
  useNodesState,
  useReactFlow,
  type Connection,
  type EdgeChange,
  type EdgeTypes,
  type NodeTypes,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { useCallback, useEffect } from "react";
import { useGraphStore } from "../../store/graph";
import { usePositionStore } from "../../store/positions";
import { graphToFlow } from "../../hooks/useGraph";
import { EntityNode } from "./nodes/EntityNode";
import { RouteNode } from "./nodes/RouteNode";
import { StorageNode } from "./nodes/StorageNode";
import { UseCaseNode } from "./nodes/UseCaseNode";
import { PermissionEdge } from "./edges/PermissionEdge";
import { RouteEdge } from "./edges/RouteEdge";
import { StorageEdge } from "./edges/StorageEdge";

const nodeTypes: NodeTypes = {
  entityNode: EntityNode,
  useCaseNode: UseCaseNode,
  routeNode: RouteNode,
  storageNode: StorageNode,
};

const edgeTypes: EdgeTypes = {
  storageEdge: StorageEdge,
  permissionEdge: PermissionEdge,
  routeEdge: RouteEdge,
};

interface FlowCanvasProps {
  onNodeSelect: (nodeId: string | null) => void;
}

export function FlowCanvas({ onNodeSelect }: FlowCanvasProps) {
  const graph = useGraphStore((s) => s.graph);
  const positions = usePositionStore((s) => s.positions);
  const savePosition = usePositionStore((s) => s.save);

  // Store actions
  const addEntity = useGraphStore((s) => s.addEntity);
  const addUseCase = useGraphStore((s) => s.addUseCase);
  const addRoute = useGraphStore((s) => s.addRoute);
  const addStorageEntity = useGraphStore((s) => s.addStorageEntity);
  const linkRouteToUseCase = useGraphStore((s) => s.linkRouteToUseCase);
  const addStorageNeed = useGraphStore((s) => s.addStorageNeed);
  const addPermissionNeed = useGraphStore((s) => s.addPermissionNeed);
  const removeStorageNeed = useGraphStore((s) => s.removeStorageNeed);
  const removePermissionNeed = useGraphStore((s) => s.removePermissionNeed);
  const disconnectRoute = useGraphStore((s) => s.disconnectRoute);

  const [nodes, setNodes, onNodesChange] = useNodesState([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState([]);
  const { screenToFlowPosition } = useReactFlow();

  // ── Single source of truth sync ───────────────────────────────────────────
  // React Flow state is a pure view of (graph, positions). Nothing else writes to it.
  useEffect(() => {
    const { nodes: n, edges: e } = graphToFlow(graph, positions);
    setNodes(n);
    setEdges(e);
  }, [graph, positions, setNodes, setEdges]);

  // ── Save dragged positions (does NOT write to graph store) ────────────────
  const onNodesChangeWrapped = useCallback(
    (changes: Parameters<typeof onNodesChange>[0]) => {
      onNodesChange(changes);
      for (const c of changes) {
        if (c.type === "position" && c.position) {
          savePosition(c.id, c.position);
        }
      }
    },
    [onNodesChange, savePosition],
  );

  // ── onConnect: only mutates the graph store, NEVER calls setEdges ─────────
  const onConnect = useCallback(
    (params: Connection) => {
      const { source, target, sourceHandle } = params;
      if (!source || !target) return;

      if (source.startsWith("route-") && target.startsWith("usecase-")) {
        linkRouteToUseCase(source.slice("route-".length), target.slice("usecase-".length));
      } else if (source.startsWith("usecase-")) {
        const ucName = source.slice("usecase-".length);
        if (sourceHandle === "permission-out") {
          const targetName = target.startsWith("entity-")
            ? target.slice("entity-".length)
            : target.slice("storage-".length);
          addPermissionNeed(ucName, targetName);
        } else {
          const entityName = target.startsWith("entity-")
            ? target.slice("entity-".length)
            : target.slice("storage-".length);
          addStorageNeed(ucName, entityName);
        }
      } else if (source.startsWith("storage-") && target.startsWith("usecase-")) {
        addStorageNeed(target.slice("usecase-".length), source.slice("storage-".length));
      }
      // No setEdges call — the useEffect above rebuilds edges from the updated graph.
    },
    [linkRouteToUseCase, addStorageNeed, addPermissionNeed],
  );

  // ── onEdgesChange: propagate selection; handle deletions via graph store ──
  const onEdgesChangeWrapped = useCallback(
    (changes: EdgeChange[]) => {
      // Pass selection/other non-removal changes through normally
      const passThrough = changes.filter((c) => c.type !== "remove");
      if (passThrough.length > 0) onEdgesChange(passThrough);

      // Handle deletions by updating the graph store (which triggers the useEffect)
      for (const c of changes) {
        if (c.type !== "remove") continue;
        const edge = edges.find((e) => e.id === c.id);
        if (!edge) continue;
        const { source, target } = edge;

        if (source.startsWith("route-") && target.startsWith("usecase-")) {
          disconnectRoute(source.slice("route-".length));
        } else if (source.startsWith("usecase-") && target.startsWith("entity-")) {
          if (edge.type === "permissionEdge") {
            removePermissionNeed(source.slice("usecase-".length), target.slice("entity-".length));
          } else {
            removeStorageNeed(source.slice("usecase-".length), target.slice("entity-".length));
          }
        } else if (source.startsWith("usecase-") && target.startsWith("storage-")) {
          removeStorageNeed(source.slice("usecase-".length), target.slice("storage-".length));
        }
      }
    },
    [edges, onEdgesChange, disconnectRoute, removeStorageNeed, removePermissionNeed],
  );

  // ── Drag from NodePalette ─────────────────────────────────────────────────
  const onDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
  }, []);

  const onDrop = useCallback(
    (e: React.DragEvent) => {
      e.preventDefault();
      const type = e.dataTransfer.getData("application/reactflow");
      if (!type) return;
      const dropPos = screenToFlowPosition({ x: e.clientX, y: e.clientY });
      const uid = String(Date.now() % 100000);

      switch (type) {
        case "entityNode": {
          const name = `Entity_${uid}`;
          savePosition(`entity-${name}`, dropPos);
          addEntity(name);
          break;
        }
        case "useCaseNode": {
          const name = `UseCase_${uid}`;
          savePosition(`usecase-${name}`, dropPos);
          addUseCase(name);
          break;
        }
        case "routeNode":
          addRoute();
          break;
        case "storageNode": {
          const name = `Storage_${uid}`;
          savePosition(`storage-${name}`, dropPos);
          addStorageEntity(name);
          break;
        }
      }
    },
    [screenToFlowPosition, savePosition, addEntity, addUseCase, addRoute, addStorageEntity],
  );

  return (
    <div className="flex-1 h-full" onDragOver={onDragOver} onDrop={onDrop}>
      <ReactFlow
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        edgeTypes={edgeTypes}
        onNodesChange={onNodesChangeWrapped}
        onEdgesChange={onEdgesChangeWrapped}
        onConnect={onConnect}
        onNodeClick={(_, node) => onNodeSelect(node.id)}
        onPaneClick={() => onNodeSelect(null)}
        fitView
        defaultEdgeOptions={{ animated: false }}
      >
        <MiniMap nodeStrokeWidth={3} zoomable pannable />
        <Controls />
        <Background variant={BackgroundVariant.Dots} gap={16} size={1} />
      </ReactFlow>
    </div>
  );
}
