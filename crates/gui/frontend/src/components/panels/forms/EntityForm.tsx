import { useForm, useFieldArray } from "react-hook-form";
import { useEffect } from "react";
import type { DomainEntity } from "../../../types/graph";
import { useGraphStore } from "../../../store/graph";

const FIELD_TYPES = ["String", "EntityId", "UserId", "bool", "i32", "i64", "f64", "Option<String>"];

interface FormData {
  name: string;
  fields: { key: string; value: string }[];
}

function entityToForm(entity: DomainEntity): FormData {
  return {
    name: entity.name,
    fields: Object.entries(entity.fields).map(([key, value]) => ({ key, value })),
  };
}

function formToEntity(data: FormData): DomainEntity {
  const fields: Record<string, string> = {};
  data.fields.forEach(({ key, value }) => {
    if (key) fields[key] = value;
  });
  return { name: data.name, fields };
}

export function EntityForm({ entity }: { entity: DomainEntity }) {
  const updateEntity = useGraphStore((s) => s.updateEntity);
  const syncToBackend = useGraphStore((s) => s.syncToBackend);

  const { register, control, handleSubmit, reset } = useForm<FormData>({
    defaultValues: entityToForm(entity),
  });

  const { fields, append, remove } = useFieldArray({ control, name: "fields" });

  useEffect(() => { reset(entityToForm(entity)); }, [entity, reset]);

  const onBlur = handleSubmit((data) => {
    updateEntity(entity.name, formToEntity(data));
    syncToBackend().catch(() => {});
  });

  return (
    <form className="space-y-3" onSubmit={(e) => e.preventDefault()}>
      <h3 className="font-semibold text-sm text-entity">Entity</h3>
      <div>
        <label className="text-xs text-gray-600">Name</label>
        <input {...register("name")} onBlur={onBlur} className="w-full border rounded px-2 py-1 text-sm mt-0.5" />
      </div>
      <div>
        <div className="flex justify-between items-center mb-1">
          <label className="text-xs text-gray-600">Fields</label>
          <button
            type="button"
            onClick={() => append({ key: "", value: "String" })}
            className="text-xs text-entity hover:underline"
          >
            + Add
          </button>
        </div>
        {fields.map((f, i) => (
          <div key={f.id} className="flex gap-1 mb-1">
            <input
              {...register(`fields.${i}.key`)}
              placeholder="name"
              onBlur={onBlur}
              className="flex-1 border rounded px-2 py-1 text-xs"
            />
            <select {...register(`fields.${i}.value`)} onBlur={onBlur} className="flex-1 border rounded px-1 py-1 text-xs">
              {FIELD_TYPES.map((t) => (
                <option key={t} value={t}>{t}</option>
              ))}
            </select>
            <button type="button" onClick={() => remove(i)} className="text-red-400 hover:text-red-600 text-xs px-1">×</button>
          </div>
        ))}
      </div>
    </form>
  );
}
