import { useEffect } from "react";
import { useForm, useFieldArray } from "react-hook-form";
import type { HttpMethod, HttpRoute, UseCaseCall } from "../../../types/graph";
import { useGraphStore } from "../../../store/graph";

interface FormData {
  method: HttpMethod;
  path: string;
  name: string;
  auth: boolean;
  use_case_name: string;
  params: { value: string }[];
  error_mapping: { key: string; value: string }[];
}

function routeToForm(route: HttpRoute): FormData {
  const ucNeed = route.needs.find((n): n is { UseCase: UseCaseCall } => "UseCase" in n);
  const hasAuth = route.needs.some((n) => "Auth" in n);
  const uc = ucNeed?.UseCase ?? { name: "", params: [], body: {}, error_mapping: {} };
  return {
    method: route.method,
    path: route.path,
    name: route.name,
    auth: hasAuth,
    use_case_name: uc.name,
    params: uc.params.map((v) => ({ value: v })),
    error_mapping: Object.entries(uc.error_mapping).map(([key, value]) => ({ key, value })),
  };
}

function formToRoute(data: FormData, original: HttpRoute): HttpRoute {
  const em: Record<string, string> = {};
  data.error_mapping.forEach(({ key, value }) => { if (key) em[key] = value; });
  const uc: UseCaseCall = {
    name: data.use_case_name,
    params: data.params.map((p) => p.value).filter(Boolean),
    body: {},
    error_mapping: em,
  };
  const needs = [
    ...(data.auth ? [{ Auth: "JWT" as const }] : []),
    { UseCase: uc },
  ];
  return { ...original, method: data.method, path: data.path, name: data.name, needs };
}

export function RouteForm({ route, index }: { route: HttpRoute; index: number }) {
  const updateRoute = useGraphStore((s) => s.updateRoute);
  const syncToBackend = useGraphStore((s) => s.syncToBackend);
  const graph = useGraphStore((s) => s.graph);
  const useCaseNames = graph.applications.flatMap((a) => a.use_cases.map((u) => u.name));

  const { register, control, handleSubmit, reset } = useForm<FormData>({
    defaultValues: routeToForm(route),
  });
  const { fields: paramFields, append: appendParam, remove: removeParam } = useFieldArray({ control, name: "params" });
  const { fields: emFields, append: appendEm, remove: removeEm } = useFieldArray({ control, name: "error_mapping" });

  useEffect(() => { reset(routeToForm(route)); }, [route, reset]);

  const onBlur = handleSubmit((data) => {
    updateRoute(index, formToRoute(data, route));
    syncToBackend().catch(() => {});
  });

  return (
    <form onBlur={onBlur} className="space-y-3">
      <h3 className="font-semibold text-sm text-route">Route</h3>
      <div className="flex gap-2">
        <div className="w-24">
          <label className="text-xs text-gray-600">Method</label>
          <select {...register("method")} className="w-full border rounded px-1 py-1 text-sm mt-0.5">
            {["GET", "POST", "PUT", "PATCH", "DELETE"].map((m) => (
              <option key={m} value={m}>{m}</option>
            ))}
          </select>
        </div>
        <div className="flex-1">
          <label className="text-xs text-gray-600">Path</label>
          <input {...register("path")} className="w-full border rounded px-2 py-1 text-sm mt-0.5 font-mono" />
        </div>
      </div>

      <div>
        <label className="text-xs text-gray-600">Name</label>
        <input {...register("name")} className="w-full border rounded px-2 py-1 text-sm mt-0.5" />
      </div>

      <div>
        <label className="text-xs text-gray-600">Use Case</label>
        <select {...register("use_case_name")} className="w-full border rounded px-2 py-1 text-sm mt-0.5">
          <option value="">— none —</option>
          {useCaseNames.map((n) => <option key={n} value={n}>{n}</option>)}
        </select>
      </div>

      <div className="flex items-center gap-2">
        <input type="checkbox" {...register("auth")} id="auth-check" />
        <label htmlFor="auth-check" className="text-xs text-gray-600">JWT Auth</label>
      </div>

      <div>
        <div className="flex justify-between items-center mb-1">
          <label className="text-xs text-gray-600">Params</label>
          <button type="button" onClick={() => appendParam({ value: "" })} className="text-xs text-route hover:underline">+ Add</button>
        </div>
        {paramFields.map((f, i) => (
          <div key={f.id} className="flex gap-1 mb-1">
            <input {...register(`params.${i}.value`)} className="flex-1 border rounded px-2 py-0.5 text-xs font-mono" />
            <button type="button" onClick={() => removeParam(i)} className="text-red-400 text-xs">×</button>
          </div>
        ))}
      </div>

      <div>
        <div className="flex justify-between items-center mb-1">
          <label className="text-xs text-gray-600">Error Mapping</label>
          <button type="button" onClick={() => appendEm({ key: "", value: "" })} className="text-xs text-route hover:underline">+ Add</button>
        </div>
        {emFields.map((f, i) => (
          <div key={f.id} className="flex gap-1 mb-1">
            <input {...register(`error_mapping.${i}.key`)} placeholder="Error" className="flex-1 border rounded px-2 py-0.5 text-xs" />
            <input {...register(`error_mapping.${i}.value`)} placeholder="HTTP status" className="flex-1 border rounded px-2 py-0.5 text-xs" />
            <button type="button" onClick={() => removeEm(i)} className="text-red-400 text-xs">×</button>
          </div>
        ))}
      </div>
    </form>
  );
}
