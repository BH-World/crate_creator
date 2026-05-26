// Mirror of crates/core/src/ir/*.rs — serde default (externally tagged) representation.

// ── adapter ──────────────────────────────────────────────────────────────────

export type HttpMethod = "GET" | "POST" | "PUT" | "DELETE" | "PATCH";

export type AuthKind = "JWT";

export interface UseCaseCall {
  name: string;
  params: string[];
  body: Record<string, string>;
  error_mapping: Record<string, string>;
}

export type HttpRouteNeed =
  | { Auth: AuthKind }
  | { UseCase: UseCaseCall };

export interface HttpRoute {
  method: HttpMethod;
  name: string;
  path: string;
  needs: HttpRouteNeed[];
}

export interface HttpAdapterConfig {
  routes: HttpRoute[];
}

export type AdapterType = { Http: HttpAdapterConfig };

export interface CrateAdapter {
  adapter_type: AdapterType;
}

// ── application ───────────────────────────────────────────────────────────────

export type IOKind =
  | { Value: string }
  | { Option: string };

export interface UserPermission {
  target: string;
  action: string;
}

export type ApplicationNeeds =
  | { Permission: UserPermission }
  | { Storage: string };

export interface Predicate {
  field: string;
  operator: string;
  value: string;
}

export type ReturnArg =
  | { Expr: string }
  | { Mapping: Record<string, string> }
  | { Args: ReturnArg[] };

export type ReturnCall =
  | { Expr: string }
  | { StorageCall: { method: string; limit: number | null; offset: number | null; predicates: Predicate[] | null; arg: ReturnArg | null } }
  | { InfrastructureCall: { method: string; args: string[] | null } };

export interface ReturnSpec {
  call: ReturnCall;
  on_err: string | null;
  on_none: string | null;
}

export interface ApplicationUseCase {
  name: string;
  ia: string | null;
  inputs: Record<string, IOKind>;
  outputs: Record<string, IOKind>;
  needs: ApplicationNeeds[];
  errors: string[];
  templates: Record<string, string>;
  returns: ReturnSpec | null;
}

export interface CrateApplication {
  use_cases: ApplicationUseCase[];
}

// ── domain ────────────────────────────────────────────────────────────────────

export interface DomainEntity {
  name: string;
  fields: Record<string, string>;
}

export interface DomainPermissions {
  targets: string[];
  actions: string[];
}

export interface CrateDomain {
  entities: DomainEntity[];
  permissions: DomainPermissions | null;
}

// ── infrastructure ────────────────────────────────────────────────────────────

export interface PsqlEntity {
  name: string;
  fields: [string, string][]; // Vec<(String, String)> → array of [name, type] pairs
}

export interface PsqlStorage {
  entities: PsqlEntity[];
}

export type StorageKind = { Psql: PsqlStorage };

export interface CrateInfrastructure {
  storages: StorageKind[];
}

// ── graph ─────────────────────────────────────────────────────────────────────

export interface CrateGraph {
  name: string;
  path: string;
  adapters: CrateAdapter[];
  domains: CrateDomain[];
  applications: CrateApplication[];
  infrastructures: CrateInfrastructure[];
}

// ── generate result ───────────────────────────────────────────────────────────

export interface GenerateSummary {
  files_created: number;
  output_path: string;
  warnings: string[];
}

// ── helpers ───────────────────────────────────────────────────────────────────

export function ioKindType(k: IOKind): string {
  return "Value" in k ? k.Value : k.Option;
}

export function ioKindIsOption(k: IOKind): boolean {
  return "Option" in k;
}

export function defaultGraph(): CrateGraph {
  return {
    name: "my_crate",
    path: "",
    adapters: [{ adapter_type: { Http: { routes: [] } } }],
    domains: [{ entities: [], permissions: null }],
    applications: [{ use_cases: [] }],
    infrastructures: [{ storages: [{ Psql: { entities: [] } }] }],
  };
}
