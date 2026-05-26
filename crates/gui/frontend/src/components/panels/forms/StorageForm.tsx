import { useEffect } from "react";
import { useForm, useFieldArray } from "react-hook-form";
import type { PsqlEntity } from "../../../types/graph";
import { useGraphStore } from "../../../store/graph";

const PSQL_TYPES = ["Primary", "String", "UserId", "EntityId", "Bool", "Int", "Float", "Text", "Timestamp"];

interface FormData {
  name: string;
  fields: { key: string; value: string }[];
}

function entityToForm(entity: PsqlEntity): FormData {
  return { name: entity.name, fields: entity.fields.map(([key, value]) => ({ key, value })) };
}

function formToEntity(data: FormData): PsqlEntity {
  return { name: data.name, fields: data.fields.filter((f) => f.key).map((f) => [f.key, f.value]) };
}

export function StorageForm({ entity }: { entity: PsqlEntity }) {
  const updateStorageEntity = useGraphStore((s) => s.updateStorageEntity);
  const syncToBackend = useGraphStore((s) => s.syncToBackend);

  const { register, control, handleSubmit, reset } = useForm<FormData>({
    defaultValues: entityToForm(entity),
  });
  const { fields, append, remove } = useFieldArray({ control, name: "fields" });

  useEffect(() => { reset(entityToForm(entity)); }, [entity, reset]);

  const onBlur = handleSubmit((data) => {
    updateStorageEntity(entity.name, formToEntity(data));
    syncToBackend().catch(() => {});
  });

  return (
    <form className="space-y-3" onSubmit={(e) => e.preventDefault()}>
      <h3 className="font-semibold text-sm text-storage">PSQL Entity</h3>
      <div>
        <label className="text-xs text-gray-600">Name</label>
        <input {...register("name")} onBlur={onBlur} className="w-full border rounded px-2 py-1 text-sm mt-0.5" />
      </div>
      <div>
        <div className="flex justify-between items-center mb-1">
          <label className="text-xs text-gray-600">Fields</label>
          <button type="button" onClick={() => append({ key: "", value: "String" })} className="text-xs text-storage hover:underline">
            + Add
          </button>
        </div>
        {fields.map((f, i) => (
          <div key={f.id} className="flex gap-1 mb-1">
            <input {...register(`fields.${i}.key`)} placeholder="column" onBlur={onBlur} className="flex-1 border rounded px-2 py-0.5 text-xs font-mono" />
            <select {...register(`fields.${i}.value`)} onBlur={onBlur} className="flex-1 border rounded px-1 py-0.5 text-xs">
              {PSQL_TYPES.map((t) => <option key={t}>{t}</option>)}
            </select>
            <button type="button" onClick={() => remove(i)} className="text-red-400 text-xs">×</button>
          </div>
        ))}
      </div>
    </form>
  );
}
