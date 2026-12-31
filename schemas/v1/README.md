# Monknux OS Frozen Schemas (`v1`)

This directory contains the **frozen v1 JSON Schema (Draft 2020-12)** contracts for Monknux OS unattended installer manifests and CLI machine-readable JSON outputs. These files are also published verbatim via GitHub Pages at `https://monknux.monkey.eng.br/schemas/v1/`.

| Schema File | Producer / Consumer | Stability |
|---|---|---|
| [`install-config.schema.json`](install-config.schema.json) | `install.yaml` (`monknux-install --config` & `--validate`) | Frozen (`v1`) |
| [`monknux-install-validate.schema.json`](monknux-install-validate.schema.json) | `monknux-install --validate <file> --json` | Frozen (`v1`) |
| [`monknuxctl-status.schema.json`](monknuxctl-status.schema.json) | `monknuxctl status --json` | Frozen (`v1`) |
| [`monknuxctl-doctor.schema.json`](monknuxctl-doctor.schema.json) | `monknuxctl doctor --json [--strict]` | Frozen (`v1`) |
| [`monknuxctl-doctor-checks.schema.json`](monknuxctl-doctor-checks.schema.json) | Programs of optional packages, read by `monknuxctl doctor` ([contract](../../docs/DOCTOR-CHECKS.md)) | Frozen (`v1`) from `0.5.0` |
| [`monknuxctl-snapshot-list.schema.json`](monknuxctl-snapshot-list.schema.json) | `monknuxctl snapshot list --json` | Frozen (`v1`) |

## Compatibility Guarantee

Within **`v1`** (`schema_version: 1`):

1. **No breaking changes:** Existing required fields will never be removed, renamed, or changed to incompatible types.
2. **Additive evolution only:** New optional fields may be added in minor releases, with documented defaults.
3. **Strict manifest parsing:** `install.yaml` enforces `deny_unknown_fields` so typos fail fast during CI/GitOps validation (`monknux-install --validate`).
4. **CI contract enforcement:** Rust unit tests across `monknux-core`, `monknuxctl`, and `monknux-install` assert that serialized Rust structs match every property, required key, and enum value declared in `schemas/v1/*.schema.json`.
5. **Major bump for breaking changes:** Any future breaking schema change requires introducing `schemas/v2/` with `schema_version: 2` while keeping `v1` support during a documented deprecation window.

## Validating in CI / GitOps

```bash
# Built-in rootless validator (recommended; also validates business rules & redacts secrets)
monknux-install --validate ./install.yaml --json

# Or with any Draft 2020-12 JSON Schema validator (e.g. check-jsonschema)
check-jsonschema --schemafile schemas/v1/install-config.schema.json install.yaml
```
