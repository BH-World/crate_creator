import {
  Background,
  BackgroundVariant,
  Controls,
  MiniMap,
  ReactFlow,
  addEdge,
  useEdgesState,
  useNodesState,
  useReactFlow,
  type Connection,
  type EdgeTypes,
  type NodeTypes,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { useCallback, useEffect, useRef } from "react";
import { useGraphStore } from "../../store/graph";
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
  const addEntity = useGraphStore((s) => s.addEntity);
  const addUseCase = useGraphStore((s) => s.addUseCase);
  const addRoute = useGraphStore((s) => s.addRoute);
  const addStorageEntity = useGraphStore((s) => s.addStorageEntity);
  const linkRouteToUseCase = useGraphStore((s) => s.linkRouteToUseCase);
  const addStorageNeed = useGraphStore((s) => s.addStorageNeed);

  const [nodes, setNodes, onNodesChange] = useNodesState([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState([]);
  const { screenToFlowPosition } = useReactFlow();

  // Track manually-dragged positions so they survive graph updates
  const savedPositions = useRef<Map<string, { x: number; y: number }>>(new Map());

  useEffect(() => {
    const { nodes: newNodes, edges: newEdges } = graphToFlow(graph);
    setNodes((prev) => {
      const posMap = new Map(prev.map((n) => [n.id, n.position]));
      // Merge saved positions (from drag) into pos map
      savedPositions.current.forEach((pos, id) => posMap.set(id, pos));
      return newNodes.map((n) => ({
        ...n,
        position: posMap.get(n.id) ?? n.position,
      }));
    });
    setEdges(newEdges);
  }, [graph, setNodes, setEdges]);

  // Save positions after user drags
  const onNodesChangeWrapper: typeof onNodesChange = useCallback(
    (changes) => {
      onNodesChange(changes);
      for (const c of changes) {
        if (c.type === "position" && c.position) {
          savedPositions.current.set(c.id, c.position);
        }
      }
    },
    [onNodesChange]
  );

  const onConnect = useCallback(
    (params: Connection) => {
      const { source, target } = params;
      if (!source || !target) return;

      if (source.startsWith("route-") && target.startsWith("usecase-")) {
        linkRouteToUseCase(source.slice("route-".length), target.slice("usecase-".length));
      } else if (source.startsWith("usecase-") && target.startsWith("entity-")) {
        addStorageNeed(source.slice("usecase-".length), target.slice("entity-".length));
      }

      setEdges((eds) => addEdge(params, eds));
    },
    [linkRouteToUseCase, addStorageNeed, setEdges]
  );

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
          savedPositions.current.set(`entity-${name}`, dropPos);
          addEntity(name);
          break;
        }
        case "useCaseNode": {
          const name = `UseCase_${uid}`;
          savedPositions.current.set(`usecase-${name}`, dropPos);
          addUseCase(name);
          break;
        }
        case "routeNode":
          addRoute();
          break;
        case "storageNode": {
          const name = `Storage_${uid}`;
          savedPositions.current.set(`storage-${name}`, dropPos);
          addStorageEntity(name);
          break;
        }
      }
    },
    [screenToFlowPosition, addEntity, addUseCase, addRoute, addStorageEntity]
  );

  return (
    <div className="flex-1 h-full" onDragOver={onDragOver} onDrop={onDrop}>
      <ReactFlow
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        edgeTypes={edgeTypes}
        onNodesChange={onNodesChangeWrapper}
        onEdgesChange={onEdgesChange}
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
