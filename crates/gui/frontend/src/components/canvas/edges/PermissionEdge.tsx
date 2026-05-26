import { BaseEdge, getStraightPath, type EdgeProps } from "@xyflow/react";

export function PermissionEdge({ sourceX, sourceY, targetX, targetY, ...props }: EdgeProps) {
  const [path] = getStraightPath({ sourceX, sourceY, targetX, targetY });
  return (
    <BaseEdge
      path={path}
      {...props}
      style={{ stroke: "#8B5CF6", strokeWidth: 2, strokeDasharray: "5,3" }}
    />
  );
}
