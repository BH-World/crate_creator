import { BaseEdge, getBezierPath, type EdgeProps } from "@xyflow/react";

export function RouteEdge({
  sourceX,
  sourceY,
  sourcePosition,
  targetX,
  targetY,
  targetPosition,
  ...props
}: EdgeProps) {
  const [path] = getBezierPath({ sourceX, sourceY, sourcePosition, targetX, targetY, targetPosition });
  return <BaseEdge path={path} {...props} style={{ stroke: "#10B981", strokeWidth: 2 }} />;
}
