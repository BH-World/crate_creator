import { create } from "zustand";
import { temporal } from "zundo";
import {
  type ApplicationNeeds,
  type ApplicationUseCase,
  type CrateGraph,
  type DomainEntity,
  type HttpRoute,
  type PsqlEntity,
  type UseCaseCall,
  type UserPermission,
  defaultGraph,
} from "../types/graph";
import { ipc } from "../types/ipc";
import { usePositionStore } from "./positions";

interface GraphStore {
  graph: CrateGraph;
  validationErrors: string[];
  isDirty: boolean;

  setGraph: (graph: CrateGraph) => void;

  // Entity mutations
  addEntity: (name: string) => void;
  updateEntity: (name: string, entity: DomainEntity) => void;
  removeEntity: (name: string) => void;

  // UseCase mutations
  addUseCase: (name: string) => void;
  updateUseCase: (name: string, uc: ApplicationUseCase) => void;
  removeUseCase: (name: string) => void;

  // Connection mutations — these are the only way edges get created/deleted.
  addStorageNeed: (ucName: string, entityName: string) => void;
  removeStorageNeed: (ucName: string, entityName: string) => void;
  addPermissionNeed: (ucName: string, target: string) => void;
  removePermissionNeed: (ucName: string, target: string) => void;

  // Route mutations
  addRoute: () => void;
  updateRoute: (index: number, route: HttpRoute) => void;
  removeRoute: (index: number) => void;
  linkRouteToUseCase: (routeName: string, ucName: string) => void;
  disconnectRoute: (routeName: string) => void;

  // StorageNode mutations
  addStorageEntity: (name: string) => void;
  removeStorageEntity: (name: string) => void;
  updateStorageEntity: (name: string, entity: PsqlEntity) => void;

  setValidationErrors: (errs: string[]) => void;
  setDirty: (dirty: boolean) => void;

  syncToBackend: () => Promise<void>;
  validate: () => Promise<void>;
  importJson: (json: string) => Promise<void>;
  exportJson: () => Promise<string>;
}

export const useGraphStore = create<GraphStore>()(
  temporal((set, get) => ({
    graph: defaultGraph(),
    validationErrors: [],
    isDirty: false,

    setGraph: (graph) => {
      usePositionStore.getState().clear();
      set({ graph, isDirty: false });
    },

    addEntity: (name) =>
      set((s) => {
        const d = s.graph.domains[0];
        if (!d || d.entities.some((e) => e.name === name)) return s;
        const entity: DomainEntity = { name, fields: {} };
        return {
          graph: { ...s.graph, domains: [{ ...d, entities: [...d.entities, entity] }] },
          isDirty: true,
        };
      }),

    updateEntity: (name, entity) =>
      set((s) => {
        const d = s.graph.domains[0];
        if (!d) return s;
        return {
          graph: { ...s.graph, domains: [{ ...d, entities: d.entities.map((e) => (e.name === name ? entity : e)) }] },
          isDirty: true,
        };
      }),

    removeEntity: (name) =>
      set((s) => {
        const d = s.graph.domains[0];
        if (!d) return s;
        return {
          graph: { ...s.graph, domains: [{ ...d, entities: d.entities.filter((e) => e.name !== name) }] },
          isDirty: true,
        };
      }),

    addUseCase: (name) =>
      set((s) => {
        const app = s.graph.applications[0];
        if (!app || app.use_cases.some((u) => u.name === name)) return s;
        const uc: ApplicationUseCase = {
          name, ia: null, inputs: {}, outputs: {}, needs: [], errors: [], templates: {}, returns: null,
        };
        return {
          graph: { ...s.graph, applications: [{ ...app, use_cases: [...app.use_cases, uc] }] },
          isDirty: true,
        };
      }),

    updateUseCase: (name, uc) =>
      set((s) => {
        const app = s.graph.applications[0];
        if (!app) return s;
        return {
          graph: { ...s.graph, applications: [{ ...app, use_cases: app.use_cases.map((u) => (u.name === name ? uc : u)) }] },
          isDirty: true,
        };
      }),

    removeUseCase: (name) =>
      set((s) => {
        const app = s.graph.applications[0];
        if (!app) return s;
        return {
          graph: { ...s.graph, applications: [{ ...app, use_cases: app.use_cases.filter((u) => u.name !== name) }] },
          isDirty: true,
        };
      }),

    addStorageNeed: (ucName, entityName) =>
      set((s) => {
        const app = s.graph.applications[0];
        if (!app) return s;
        const need: ApplicationNeeds = { Storage: entityName };
        const use_cases = app.use_cases.map((u) => {
          if (u.name !== ucName) return u;
          if (u.needs.some((n) => "Storage" in n && n.Storage === entityName)) return u;
          return { ...u, needs: [...u.needs, need] };
        });
        return { graph: { ...s.graph, applications: [{ ...app, use_cases }] }, isDirty: true };
      }),

    removeStorageNeed: (ucName, entityName) =>
      set((s) => {
        const app = s.graph.applications[0];
        if (!app) return s;
        const use_cases = app.use_cases.map((u) => {
          if (u.name !== ucName) return u;
          return { ...u, needs: u.needs.filter((n) => !("Storage" in n && n.Storage === entityName)) };
        });
        return { graph: { ...s.graph, applications: [{ ...app, use_cases }] }, isDirty: true };
      }),

    addPermissionNeed: (ucName, target) =>
      set((s) => {
        const app = s.graph.applications[0];
        if (!app) return s;
        const perm: UserPermission = { target, action: "read" };
        const need: ApplicationNeeds = { Permission: perm };
        const use_cases = app.use_cases.map((u) => {
          if (u.name !== ucName) return u;
          if (u.needs.some((n) => "Permission" in n && n.Permission.target === target)) return u;
          return { ...u, needs: [...u.needs, need] };
        });
        return { graph: { ...s.graph, applications: [{ ...app, use_cases }] }, isDirty: true };
      }),

    removePermissionNeed: (ucName, target) =>
      set((s) => {
        const app = s.graph.applications[0];
        if (!app) return s;
        const use_cases = app.use_cases.map((u) => {
          if (u.name !== ucName) return u;
          return { ...u, needs: u.needs.filter((n) => !("Permission" in n && n.Permission.target === target)) };
        });
        return { graph: { ...s.graph, applications: [{ ...app, use_cases }] }, isDirty: true };
      }),

    addRoute: () =>
      set((s) => {
        const adapter = s.graph.adapters[0];
        if (!adapter || !("Http" in adapter.adapter_type)) return s;
        const http = adapter.adapter_type.Http;
        const uc: UseCaseCall = { name: "", params: [], body: {}, error_mapping: {} };
        const route: HttpRoute = {
          method: "GET",
          name: `route_${http.routes.length + 1}`,
          path: "/",
          needs: [{ UseCase: uc }],
        };
        return {
          graph: { ...s.graph, adapters: [{ adapter_type: { Http: { routes: [...http.routes, route] } } }] },
          isDirty: true,
        };
      }),

    updateRoute: (index, route) =>
      set((s) => {
        const adapter = s.graph.adapters[0];
        if (!adapter || !("Http" in adapter.adapter_type)) return s;
        const http = adapter.adapter_type.Http;
        const routes = http.routes.map((r, i) => (i === index ? route : r));
        return {
          graph: { ...s.graph, adapters: [{ adapter_type: { Http: { routes } } }] },
          isDirty: true,
        };
      }),

    removeRoute: (index) =>
      set((s) => {
        const adapter = s.graph.adapters[0];
        if (!adapter || !("Http" in adapter.adapter_type)) return s;
        const http = adapter.adapter_type.Http;
        const routes = http.routes.filter((_, i) => i !== index);
        return {
          graph: { ...s.graph, adapters: [{ adapter_type: { Http: { routes } } }] },
          isDirty: true,
        };
      }),

    linkRouteToUseCase: (routeName, ucName) =>
      set((s) => {
        const adapter = s.graph.adapters[0];
        if (!adapter || !("Http" in adapter.adapter_type)) return s;
        const http = adapter.adapter_type.Http;
        const routes = http.routes.map((r) => {
          if (r.name !== routeName) return r;
          const uc: UseCaseCall = { name: ucName, params: [], body: {}, error_mapping: {} };
          const needs = r.needs.filter((n) => !("UseCase" in n));
          return { ...r, needs: [...needs, { UseCase: uc }] };
        });
        return {
          graph: { ...s.graph, adapters: [{ adapter_type: { Http: { routes } } }] },
          isDirty: true,
        };
      }),

    disconnectRoute: (routeName) =>
      set((s) => {
        const adapter = s.graph.adapters[0];
        if (!adapter || !("Http" in adapter.adapter_type)) return s;
        const http = adapter.adapter_type.Http;
        const routes = http.routes.map((r) => {
          if (r.name !== routeName) return r;
          return { ...r, needs: r.needs.filter((n) => !("UseCase" in n)) };
        });
        return {
          graph: { ...s.graph, adapters: [{ adapter_type: { Http: { routes } } }] },
          isDirty: true,
        };
      }),

    addStorageEntity: (name) =>
      set((s) => {
        const infra = s.graph.infrastructures[0];
        if (!infra) return s;
        const storages = infra.storages.map((st) => {
          if (!("Psql" in st)) return st;
          if (st.Psql.entities.some((e) => e.name === name)) return st;
          const entity: PsqlEntity = { name, fields: [["id", "Primary"]] };
          return { Psql: { entities: [...st.Psql.entities, entity] } };
        });
        return { graph: { ...s.graph, infrastructures: [{ storages }] }, isDirty: true };
      }),

    removeStorageEntity: (name) =>
      set((s) => {
        const infra = s.graph.infrastructures[0];
        if (!infra) return s;
        const storages = infra.storages.map((st) => {
          if (!("Psql" in st)) return st;
          return { Psql: { entities: st.Psql.entities.filter((e) => e.name !== name) } };
        });
        return { graph: { ...s.graph, infrastructures: [{ storages }] }, isDirty: true };
      }),

    updateStorageEntity: (name, entity) =>
      set((s) => {
        const infra = s.graph.infrastructures[0];
        if (!infra) return s;
        const storages = infra.storages.map((st) => {
          if (!("Psql" in st)) return st;
          return { Psql: { entities: st.Psql.entities.map((e) => (e.name === name ? entity : e)) } };
        });
        return { graph: { ...s.graph, infrastructures: [{ storages }] }, isDirty: true };
      }),

    setValidationErrors: (errs) => set({ validationErrors: errs }),
    setDirty: (dirty) => set({ isDirty: dirty }),

    syncToBackend: async () => { await ipc.syncGraph(get().graph); },

    validate: async () => {
      await get().syncToBackend();
      try {
        await ipc.validateGraph();
        get().setValidationErrors([]);
      } catch (errs) {
        get().setValidationErrors(errs as string[]);
      }
    },

    importJson: async (json: string) => {
      const graph = await ipc.parseJson(json);
      usePositionStore.getState().clear();
      set({ graph, isDirty: false, validationErrors: [] });
    },

    exportJson: async () => {
      await get().syncToBackend();
      return ipc.exportJson();
    },
  }))
);
