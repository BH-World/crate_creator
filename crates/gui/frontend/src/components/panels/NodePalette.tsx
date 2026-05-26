interface PaletteItem {
  type: string;
  label: string;
  color: string;
  description: string;
}

const ITEMS: PaletteItem[] = [
  { type: "entityNode",  label: "Entity",   color: "border-entity  bg-entity/10  text-entity",  description: "Domain entity with fields" },
  { type: "useCaseNode", label: "Use Case", color: "border-usecase bg-usecase/10 text-usecase", description: "Application use case" },
  { type: "routeNode",   label: "Route",    color: "border-route   bg-route/10   text-route",   description: "HTTP endpoint" },
  { type: "storageNode", label: "Storage",  color: "border-storage bg-storage/10 text-storage", description: "PSQL entity" },
];

export function NodePalette() {
  return (
    <aside className="w-48 border-r border-gray-200 bg-gray-50 flex flex-col gap-2 p-3 overflow-y-auto">
      <p className="text-xs font-semibold text-gray-500 uppercase tracking-wider mb-1">Nodes</p>
      {ITEMS.map((item) => (
        <div
          key={item.type}
          className={`cursor-grab rounded-lg border-2 p-2 select-none ${item.color}`}
          draggable
          onDragStart={(e) => {
            e.dataTransfer.setData("application/reactflow", item.type);
            e.dataTransfer.effectAllowed = "move";
          }}
        >
          <p className="font-semibold text-sm">{item.label}</p>
          <p className="text-xs opacity-70">{item.description}</p>
        </div>
      ))}
    </aside>
  );
}
