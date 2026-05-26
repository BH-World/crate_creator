import { useEffect, useRef } from "react";
import { useGraphStore } from "../store/graph";

const DEBOUNCE_MS = 500;

export function useValidation() {
  const graph = useGraphStore((s) => s.graph);
  const validate = useGraphStore((s) => s.validate);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      validate().catch(() => {});
    }, DEBOUNCE_MS);
    return () => {
      if (timer.current) clearTimeout(timer.current);
    };
  }, [graph, validate]);
}
