import { create } from "zustand";

interface PositionStore {
  positions: Record<string, { x: number; y: number }>;
  save: (nodeId: string, pos: { x: number; y: number }) => void;
  clear: () => void;
}

// Separate from the graph store so node drags don't pollute the undo history.
export const usePositionStore = create<PositionStore>((set) => ({
  positions: {},
  save: (nodeId, pos) =>
    set((s) => ({ positions: { ...s.positions, [nodeId]: pos } })),
  clear: () => set({ positions: {} }),
}));
