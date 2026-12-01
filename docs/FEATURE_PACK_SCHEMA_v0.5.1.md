# Feature Pack Manifest Schema Contract

Version: 0.5.1 — normative field contract

Required fields: `schema_version`, `feature_id`, `feature_version`, `display_name`, `description`,
`entrypoint` (must identify `FITUR.md`), `capabilities_requested`, `dependencies`, `runtime_bindings`,
`compatibility`, `provenance`, `integrity` and `resource_profile`.

Feature ID/version are immutable identifiers; updates create new versions. Dependencies are
version-constrained and resolved deterministically. Requested capabilities are not granted capabilities.
Runtime bindings reference registered adapter IDs and interface versions; they do not embed executable
authority. Remote publisher trust is deferred; remote packs are not accepted in the initial PoC.
Unknown required schema versions fail closed. Optional extensions require namespacing. FITUR.md is
mandatory knowledge and is not executable.

Acceptance: bundled packs validate against one pinned schema; missing fields, duplicate IDs,
dependency cycles, unsupported versions and unregistered bindings are rejected.
