import { useState, useEffect } from "react";
import { useForm, useFieldArray } from "react-hook-form";
import type { ApplicationNeeds, ApplicationUseCase, IOKind } from "../../../types/graph";
import { useGraphStore } from "../../../store/graph";

const IO_TYPES = ["String", "EntityId", "UserId", "bool", "i32", "f64", "Vec<String>"];
const TABS = ["I/O", "Errors", "Needs", "Returns", "IA"] as const;

interface IORow { key: string; type: string; optional: boolean }

interface FormData {
  name: string;
  inputs: IORow[];
  outputs: IORow[];
  errors: string;
  ia: string;
  returns_expr: string;
}

function ioMapToRows(m: Record<string, IOKind>): IORow[] {
  return Object.entries(m).map(([key, v]) => ({
    key,
    type: "Value" in v ? v.Value : v.Option,
    optional: "Option" in v,
  }));
}

function rowsToIoMap(rows: IORow[]): Record<string, IOKind> {
  const out: Record<string, IOKind> = {};
  rows.forEach(({ key, type, optional }) => {
    if (!key) return;
    out[key] = optional ? { Option: type } : { Value: type };
  });
  return out;
}

export function UseCaseForm({ useCase }: { useCase: ApplicationUseCase }) {
  const updateUseCase = useGraphStore((s) => s.updateUseCase);
  const syncToBackend = useGraphStore((s) => s.syncToBackend);
  const graph = useGraphStore((s) => s.graph);

  const [tab, setTab] = useState<typeof TABS[number]>("I/O");
  const [inputs, setInputs] = useState<IORow[]>(() => ioMapToRows(useCase.inputs));
  const [outputs, setOutputs] = useState<IORow[]>(() => ioMapToRows(useCase.outputs));
  const [needs, setNeeds] = useState<ApplicationNeeds[]>(useCase.needs);

  const { register, handleSubmit, reset } = useForm<FormData>({
    defaultValues: {
      name: useCase.name,
      errors: useCase.errors.join(", "),
      ia: useCase.ia ?? "",
      returns_expr: useCase.returns?.call && "Expr" in useCase.returns.call
        ? useCase.returns.call.Expr
        : "",
    },
  });

  useEffect(() => {
    reset({
      name: useCase.name,
      errors: useCase.errors.join(", "),
      ia: useCase.ia ?? "",
      returns_expr: "",
    });
    setInputs(ioMapToRows(useCase.inputs));
    setOutputs(ioMapToRows(useCase.outputs));
    setNeeds(useCase.needs);
  }, [useCase, reset]);

  const save = handleSubmit((data) => {
    const updated: ApplicationUseCase = {
      ...useCase,
      name: data.name,
      inputs: rowsToIoMap(inputs),
      outputs: rowsToIoMap(outputs),
      errors: data.errors.split(",").map((s) => s.trim()).filter(Boolean),
      ia: data.ia || null,
      needs,
      returns: data.returns_expr
        ? { call: { Expr: data.returns_expr }, on_err: null, on_none: null }
        : useCase.returns,
    };
    updateUseCase(useCase.name, updated);
    syncToBackend().catch(() => {});
  });

  const allEntities = graph.domains.flatMap((d) => d.entities.map((e) => e.name));

  return (
    <form onBlur={save} className="space-y-3">
      <h3 className="font-semibold text-sm text-usecase">Use Case</h3>
      <div>
        <label className="text-xs text-gray-600">Name</label>
        <input {...register("name")} className="w-full border rounded px-2 py-1 text-sm mt-0.5" />
      </div>

      {/* Tabs */}
      <div className="flex gap-1 border-b border-gray-200">
        {TABS.map((t) => (
          <button
            key={t}
            type="button"
            onClick={() => setTab(t)}
            className={`text-xs px-2 py-1 ${tab === t ? "border-b-2 border-usecase font-semibold text-usecase" : "text-gray-500"}`}
          >
            {t}
          </button>
        ))}
      </div>

      {tab === "I/O" && (
        <div className="space-y-2">
          <IOTable label="Inputs" rows={inputs} onChange={setInputs} />
          <IOTable label="Outputs" rows={outputs} onChange={setOutputs} />
        </div>
      )}

      {tab === "Errors" && (
        <div>
          <label className="text-xs text-gray-600">Errors (comma-separated)</label>
          <input {...register("errors")} className="w-full border rounded px-2 py-1 text-sm mt-0.5" />
        </div>
      )}

      {tab === "Needs" && (
        <div className="space-y-1">
          <div className="flex justify-between items-center">
            <label className="text-xs text-gray-600">Needs</label>
            <button
              type="button"
              onClick={() => {
                const entity = allEntities[0] ?? "Entity";
                setNeeds((n) => [...n, { Storage: entity }]);
              }}
              className="text-xs text-usecase hover:underline"
            >
              + Storage
            </button>
          </div>
          {needs.map((n, i) => (
            <div key={i} className="flex gap-1 items-center">
              {"Storage" in n ? (
                <select
                  value={n.Storage}
                  onChange={(e) => {
                    const copy = [...needs];
                    copy[i] = { Storage: e.target.value };
                    setNeeds(copy);
                  }}
                  className="flex-1 border rounded px-1 py-0.5 text-xs"
                >
                  {allEntities.map((en) => <option key={en}>{en}</option>)}
                </select>
              ) : (
                <span className="flex-1 text-xs text-gray-500">Permission</span>
              )}
              <button type="button" onClick={() => setNeeds((ns) => ns.filter((_, j) => j !== i))} className="text-red-400 text-xs">×</button>
            </div>
          ))}
        </div>
      )}

      {tab === "Returns" && (
        <div>
          <label className="text-xs text-gray-600">Return expression</label>
          <textarea
            {...register("returns_expr")}
            rows={3}
            className="w-full border rounded px-2 py-1 text-xs font-mono mt-0.5"
          />
        </div>
      )}

      {tab === "IA" && (
        <div>
          <label className="text-xs text-gray-600">AI prompt</label>
          <textarea
            {...register("ia")}
            rows={5}
            placeholder="Describe the logic for this use case…"
            className="w-full border rounded px-2 py-1 text-xs mt-0.5"
          />
        </div>
      )}
    </form>
  );
}

function IOTable({
  label,
  rows,
  onChange,
}: {
  label: string;
  rows: IORow[];
  onChange: (r: IORow[]) => void;
}) {
  return (
    <div>
      <div className="flex justify-between items-center mb-0.5">
        <label className="text-xs text-gray-600">{label}</label>
        <button
          type="button"
          onClick={() => onChange([...rows, { key: "", type: "String", optional: false }])}
          className="text-xs text-usecase hover:underline"
        >
          + Add
        </button>
      </div>
      {rows.map((r, i) => (
        <div key={i} className="flex gap-1 mb-1">
          <input
            value={r.key}
            onChange={(e) => {
              const copy = [...rows];
              copy[i] = { ...r, key: e.target.value };
              onChange(copy);
            }}
            placeholder="name"
            className="flex-1 border rounded px-2 py-0.5 text-xs"
          />
          <select
            value={r.type}
            onChange={(e) => {
              const copy = [...rows];
              copy[i] = { ...r, type: e.target.value };
              onChange(copy);
            }}
            className="flex-1 border rounded px-1 py-0.5 text-xs"
          >
            {["String", "EntityId", "UserId", "bool", "i32", "f64"].map((t) => (
              <option key={t}>{t}</option>
            ))}
          </select>
          <label className="flex items-center gap-0.5 text-xs text-gray-500">
            <input
              type="checkbox"
              checked={r.optional}
              onChange={(e) => {
                const copy = [...rows];
                copy[i] = { ...r, optional: e.target.checked };
                onChange(copy);
              }}
            />
            ?
          </label>
          <button type="button" onClick={() => onChange(rows.filter((_, j) => j !== i))} className="text-red-400 text-xs">×</button>
        </div>
      ))}
    </div>
  );
}
