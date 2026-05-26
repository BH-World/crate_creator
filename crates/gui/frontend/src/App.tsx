import { useState } from "react";
import { ReactFlowProvider } from "@xyflow/react";
import { FlowCanvas } from "./components/canvas/FlowCanvas";
import { Inspector } from "./components/panels/Inspector";
import { NodePalette } from "./components/panels/NodePalette";
import { StatusBar } from "./components/toolbar/GenerateButton";
import { Toolbar } from "./components/toolbar/Toolbar";
import { useValidation } from "./hooks/useValidation";

export function App() {
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);
  useValidation();

  return (
    <div className="flex flex-col h-screen bg-gray-100">
      <Toolbar />
      <div className="flex flex-1 overflow-hidden">
        <NodePalette />
        <ReactFlowProvider>
          <FlowCanvas onNodeSelect={setSelectedNodeId} />
        </ReactFlowProvider>
        <Inspector selectedNodeId={selectedNodeId} />
      </div>
      <StatusBar />
    </div>
  );
}
