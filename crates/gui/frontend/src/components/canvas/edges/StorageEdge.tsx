import { BaseEdge, getStraightPath, type EdgeProps } from "@xyflow/react";

export function StorageEdge({ sourceX, sourceY, targetX, targetY, ...props }: EdgeProps) {
  const [path] = getStraightPath({ sourceX, sourceY, targetX, targetY });
  return <BaseEdge path={path} {...props} style={{ stroke: "#F59E0B", strokeWidth: 2 }} />;
}
