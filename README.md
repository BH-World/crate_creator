# crate_creator

A code generator that produces a complete, structured Rust crate from a single JSON configuration file. Describe your domain entities, use cases, HTTP routes, and storage needs — the tool writes the boilerplate.

## What it generates

Given a JSON config, the tool emits a ready-to-compile Rust crate with this layout:

```
<crate-name>/
├── Cargo.toml
├── src/
│   ├── main.rs                          # async entry point with HTTP server bootstrap
│   ├── lib.rs                           # re-exports
│   ├── domains/
│   │   ├── <entity>.rs                  # domain struct + Entity/NamedEntity impls
│   │   └── permissions.rs               # permission target/action enums
│   ├── applications/
│   │   └── <use_case>.rs                # Input/Output/Error structs, trait, impl block
│   ├── adapters/
│   │   └── http/
│   │       ├── presenter.rs             # HTTP presenter struct + router
│   │       └── <route_name>.rs          # route handler function
│   └── infrastructures/
│       └── storage/psql/
│           ├── <entity>.rs              # SQLx storage impl (CRUD + list)
│           └── migrations.rs            # embedded SQL migrations
```

The architecture follows hexagonal principles: domain is dependency-free, applications depend only on traits, adapters and infrastructure implement those traits.

## Installation

```bash
git clone <repo>
cd crate_creator
cargo build --release
```

The binary is at `target/release/cli`.

## Usage

```bash
cargo run -p cli -- --file <config.json> --output <output-dir>

# With AI-assisted logic generation (requires ANTHROPIC_API_KEY):
cargo run -p cli -- --file <config.json> --output <output-dir> --ai
```

**Options:**

| Flag | Default | Description |
|------|---------|-------------|
| `-f, --file` | *(required)* | Path to the JSON config file |
| `-o, --output` | `./crate` | Directory where the crate is written |
| `--ai` | `false` | Use Claude to generate use case execute bodies |

**Environment variables (for `--ai`):**

| Variable | Description |
|----------|-------------|
| `ANTHROPIC_API_KEY` | Your Anthropic API key |
| `ANTHROPIC_MODEL` | Model to use (default: `claude-sonnet-4-20250514`) |

Place these in a `.env` file at the project root — `dotenvy` loads it automatically.

## JSON config reference

The config file has five top-level keys:

```json
{
  "name": "my_crate",
  "domains": { ... },
  "applications": { ... },
  "adapters": { ... },
  "infrastructures": { ... }
}
```

### `domains`

Declares your domain entities and the permission vocabulary.

```json
"domains": {
  "entities": {
    "House": {
      "id": "EntityId",
      "name": "String",
      "owner_id": "UserId"
    }
  },
  "permissions": {
    "targets": ["house"],
    "actions": ["create", "read", "update", "delete"]
  }
}
```

**Field types:** any Rust type (`String`, `i64`, `bool`, `EntityId`, `UserId`, `Option<EntityId>`, …). Fields named `id` and `name` get special trait impls (`Entity`, `NamedEntity`).

### `applications`

Declares use cases. Each use case gets its own file with `Input`, `Output`, `Error`, a trait, and a struct implementation.

```json
"applications": {
  "use_cases": {
    "GetHouse": {
      "input": { "id": "EntityId" },
      "output": "House",
      "errors": ["NotFound", "Forbidden"],
      "needs": {
        "storage": "House",
        "permission": { "target": "house", "action": "read" }
      },
      "returns": {
        "target": "storage",
        "method": "find_one",
        "arg": "input.id",
        "on_err": "Unknown",
        "on_none": "NotFound"
      }
    }
  }
}
```

**`input` / `output`** can be:
- A string `"House"` → single value field named `value`
- An object `{ "houses": ["House"] }` → explicit named fields; `["T"]` means `Vec<T>`
- A field name ending in `?` (e.g. `"name?"`) → `Option<T>`

**`needs`:**
- `"storage": "EntityName"` → injects a `Storage<Entity>` into the struct
- `"permission": { "target": "…", "action": "…" }` → injects a `PermissionService` and generates a permission check at the start of `execute`

**`errors`:** list of error variant names. An `Unknown(String)` variant is always added.

**`returns`** (optional) — specifies the `execute` body:

| `target` | Required fields | Description |
|----------|----------------|-------------|
| `"storage"` | `method`, optionally `arg`, `limit`, `offset`, `predicates`, `on_err`, `on_none` | Calls a storage method |
| `"infrastructure"` | `method`, optionally `args` | Calls a method on `self` |
| `"expr"` | `expr` | Emits a raw Rust expression |

Storage methods: `find_one`, `list`, `create`, `update`, `update_one`, `delete`.

**`ia`** (optional string) — when `--ai` is passed, this prompt is sent to Claude to write the `execute` body instead of the generated skeleton.

Multiple named applications are also supported:

```json
"applications": {
  "house_app": { "use_cases": { ... } },
  "user_app":  { "use_cases": { ... } }
}
```

### `adapters`

Declares HTTP routes. Each route maps to a handler file and wires to a use case.

```json
"adapters": {
  "http": {
    "routes": {
      "GET": [
        {
          "path": "/{id:EntityId}",
          "name": "get_house",
          "auth": "jwt",
          "use_case": {
            "name": "GetHouse",
            "params": ["id"],
            "error_mapping": {
              "NotFound": "NOT_FOUND",
              "Forbidden": "FORBIDDEN",
              "Unknown": "INTERNAL_SERVER_ERROR"
            }
          }
        }
      ],
      "POST": [
        {
          "path": "/",
          "name": "create_house",
          "auth": "jwt",
          "body": { "name": "String" },
          "use_case": {
            "name": "CreateHouse",
            "params": ["name"],
            "error_mapping": { "Unknown": "INTERNAL_SERVER_ERROR" }
          }
        }
      ]
    }
  }
}
```

- **`path`**: Axum-style path. Typed path params use `{name:Type}` (e.g. `{id:EntityId}`, `{qty:i64}`).
- **`auth`**: `"jwt"` adds a JWT auth guard that extracts the caller's `UserId`.
- **`body`**: maps JSON body fields to types; these are passed to the use case input.
- **`params`**: lists which path/body/user fields to forward to the use case.
- **`error_mapping`**: maps use case error variants to HTTP status code names.

Supported HTTP verbs: `GET`, `POST`, `PUT`, `PATCH`, `DELETE`.

### `infrastructures`

Declares PostgreSQL storage entities. Each entry produces a full SQLx implementation with `find_one`, `find_many`, `list`, `create`, `update_one`, `delete`, and an embedded migration.

```json
"infrastructures": {
  "storage": {
    "psql": {
      "entities": [
        {
          "name": "House",
          "fields": {
            "id": "Primary",
            "name": "String",
            "owner_id": "UserId"
          }
        }
      ]
    }
  }
}
```

**Storage field types:** `Primary` (auto-increment primary key mapped to `EntityId`), `EntityId`, `UserId`, `String`, `i64`, `bool`, `Option<T>`, or any Rust type.

## Examples

Two ready-to-run configs live in `configs/`:

```bash
# Simple CRUD service for a "House" entity
cargo run -p cli -- --file configs/house.json --output /tmp/out

# JRPG inventory service with multiple entities and permission checks
cargo run -p cli -- --file configs/jrpg_inventory.json --output /tmp/out
```

## AI mode

When `--ai` is enabled, any use case with an `"ia"` field gets its `execute` body generated by Claude instead of using the static skeleton. The prompt includes the function signature, declared inputs/outputs/errors, available services, and domain entity structure.

```json
"AddItemToInventory": {
  "ia": "Add the item to the inventory only if the current item count is below capacity.",
  ...
}
```

Without `--ai` (or if the API key is missing), the tool falls back to the generated skeleton and prints a warning.

## Workspace layout

```
crates/
├── core/          # IR model, validation, code generation (library)
├── parser_json/   # JSON → CrateGraph parser
├── ai/            # Claude API client, implements LogicGenerator trait
└── cli/           # CLI binary (clap)
```
