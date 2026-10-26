# NI-GW Component Implementation Review

## Review identity

```text
review_id: NI-GW-IR01
review_scope: Existing New Identity markers, owned Response/builder, approved source tests/example/docs/package; all 34 Layout IDs
source_revision: 8b019e0066aec82b14cf47487b84ccddf78ea9e3 plus identified uncommitted candidate in verification.json
review_context: NI-D08-authorized NI-TASK04 within this one bounded delivery
component_id: NI-GW
component_name: Kernel New Identity Gateway and parent-owned Response
component_classification: gateway
handler_input_mode: not applicable; no Handler
parent_usecase_blueprint_id: not applicable; independently governed Kernel capability
handler_blueprint_id: not applicable; no Handler
event_value_blueprint_id: not applicable; no Event
usecase_classification: not applicable; no owned Usecase
source_project: kernel-oss (root Cargo project)
source_role: Kernel shared Gateway and parent-owned support
realization_id: kernel-new-identity-rust
realization_role: none
language: Rust, edition 2024
supported_platforms: no platform-specific feature promise; executed only on aarch64-apple-darwin macOS host
realization_metadata_source: source-layout-manifest.md, Manifest identity
deprecation_status: not-applicable
governing_blueprint_id: kernel-new-identity-gw
governing_blueprint_version: 0.1.0
implementation_specification_id: not required; approved rationale in 06
implementation_specification_version: not applicable
source_layout_manifest: source-layout-manifest.md
language_module_specification: Rust23 at f0b884af3e3a68218c8dafaddd8a244eba6532bf
review_status: completed
review_result: realized
review_disposition: accepted
reviewer: Codex, fresh direct agent inspection, not independent human approval
review_date: 2026-10-23
```

The review triad applies only to the identified source scope. It is not the human
component-acceptance decision, qualification acceptance, closure or a release.
Crate version/tag stays 0.6.0; document/blueprint revision 0.1.0 is not a tag.
One direct test-evidence omission was corrected and reverified (NI-IR01 below).

## Governing references

Behavior and approvals resolve through [03 package identities](../../03-blueprint-package.md),
[04 readiness](../../04-blueprint-readiness.md), [06 source readiness](../../06-source-implementation-readiness.md)
and [NI-D06/07/08](../../00-work-package.md#7-decisions-approvals-and-blockers).
Exact current guide/package/source hashes and command output are retained in
[verification.json](verification.json). The original NI-D06 approval hash remains
in the Work Package; reversing only the three approved presentation/example edits
reproduces that guide. No behavioral amendment or silent baseline refresh occurred.

| Reference kind | Path or ID | Exact version or commit | Applied sections |
| --- | --- | --- | --- |
| Blueprint and consumer contract | [blueprint](../../../../../docs/gateway/new_identity/blueprint.md), [guide](../../../../../docs/gateway/new_identity/README.md), [package](../../03-blueprint-package.md) | kernel-new-identity-gw@0.1.0; individually hashed current inputs | All 18 targets; exact Rust contract, no-new-analysis approved scope |
| Source layout / realization metadata | [manifest](source-layout-manifest.md) | NI-D07-approved plan and actual hashed comparison | All file/directory/module/annotation entries; named NI-F17 exception |
| Realization Specification | [06 rationale](../../06-source-implementation-readiness.md) | NI-D07 approved | No additional platform, resource, library or implementation-specific behavior; no separate specification needed |
| Gateway Driver / platform blueprint | Not applicable | No production Driver in this component | External generation/state/cancellation contracts remain external; fixtures and teaching implementation do not qualify them |
| Delivery standard | [1-standards/29-component-delivery-and-task-decomposition.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/29-component-delivery-and-task-decomposition.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Implementation Review triad, acceptance, record independence and closure boundaries |
| Source traceability standard | [1-standards/28-source-realization-traceability.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/28-source-realization-traceability.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Annotations, target applicability, local assessments and source-test review |
| Detailed source review checklist | [5-templates/source-realization-traceability-review-checklist.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/source-realization-traceability-review-checklist.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Governed artifact identification; Annotation validity; Verification-target validity; Source-test review; Test Isolation and Setup; Error-contract Implementation Review; Human or tool reverse lookup; Final review result |
| Canonical review template | [5-templates/component-delivery-component-source-realization-review-template.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/component-delivery-component-source-realization-review-template.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | All identity, source, layout, target, test, review criteria, conditional Driver/platform, qualification, findings and triad sections |
| Gateway requirements | [6-requirements/02-gateway-requirements.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/6-requirements/02-gateway-requirements.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | No-input capability, parent-owned Response, shared execution and Errors |
| Construction requirements | [6-requirements/04-construction-requirements.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/6-requirements/04-construction-requirements.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Collection-only setter, finalization validation, immutable result; Driver-local construction not applicable |
| Delivery requirements | [6-requirements/25-component-delivery-requirements.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/6-requirements/25-component-delivery-requirements.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Review evidence, separate acceptance/qualification, exact source-state accountability |
| Rust Gateway realization | [7-specifications/rust/02-rust-gateway-specification.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/02-rust-gateway-specification.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | No-input markers and parent-owned payload over shared Gateway roles |
| Rust construction | [7-specifications/rust/03-rust-construction-specification.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/03-rust-construction-specification.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | new/Default delegation, private fields and consuming finalization |
| Rust testing | [7-specifications/rust/06-testing.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/06-testing.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Verification scope, public interfaces, errors/provenance, names and sizes |
| Rust builder | [7-specifications/rust/12-rust-builder-pattern.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/12-rust-builder-pattern.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Collected Option input, private validation and exact constructor/finalizer behavior |
| Rust module organization | [7-specifications/rust/23-rust-module-organization.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/23-rust-module-organization.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Exposure Rule, declaration leaf, response home, dedicated support homes and test companions |
| Rust derives and type classification | [7-specifications/rust/24-rust-derive-and-type-classification.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/24-rust-derive-and-type-classification.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Response support ownership, approved derives, exact redacted diagnostics and no finalized Default |
| Consumer interface guide | [5-templates/guides/consumer-interface-documentation-guide.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/guides/consumer-interface-documentation-guide.md) | f0b884af3e3a68218c8dafaddd8a244eba6532bf | Shared review questions at actual implementation; package/reference/example fidelity |

Committed governing baseline remains Standards 0.0.10. Current Standards HEAD
was rechecked at the same SHA. The 27 dirty/untracked Standards paths recorded
and hashed in Work Package section 10 are unselected proposals; they are not
attributed to this commit or adopted by this review. No Standards edit occurred.
Local AGENTS.md, README/readme-standard, docs index/catalog/testing and Cargo.toml
apply. No runtime dependency or product-doc link to delivery/Standards is added.

## Source artifact review

Each row references the manifest's exact source-project-relative path. Contents
were directly inspected; the input hash is in verification.json. Existing APIs
are retained rather than replaced. Module/docs/test roles below are not new
components or independent contract authority.

| Expected artifact | Actual artifact | Present | Correct owner | Required annotation | Public documentation | Artifact result |
| --- | --- | --- | --- | --- | --- | --- |
| NI-F01 src/gateway/new_identity/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Actual API/source rustdoc and consumer guide | Declaration/re-export-only barrel; four public names and private leaves; external consumer/compiler success. |
| NI-F02 src/gateway/new_identity/seam.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Actual API/source rustdoc and consumer guide | Exact empty marker declarations fixing NewIdentityResponse over existing no-input roles; sync/async dispatch and Error tests. |
| NI-F03 src/gateway/new_identity/response/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Actual API/source rustdoc and consumer guide | Inspected one-field immutable Response, private Option builder, presence-before-nil validation, exact Errors and manual redacted Debug; 14 unit cases and doctest. |
| NI-F04 src/gateway/new_identity/tests.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | All five marker cases discovered/passed; three former behaviors preserved with exact approved async rename; two added provenance cases. |
| NI-F05 src/gateway/new_identity/response/tests.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | All 14 ordinary-interface Response cases discovered/passed; errors, boundary vectors, replacement, clones, equality, redaction and copied access. |
| NI-F06 src/gateway/identity/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Byte-identical to pre-implementation input; legacy raw-ULID signature/deprecation retained; two legacy tests passed. |
| NI-F07 src/gateway/identity/tests.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Byte-identical legacy tests; generate_success and clone_box_success discovered/passed. |
| NI-F08 tests/new_identity_consumer.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Five public cases plus four reused fixture companions discovered/passed in external test crate; real types, markers and Send future. |
| NI-F09 tests/new_identity_compile.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Positive actual-library binary compiled/executed silently before six separately checked compiler negatives; cleanup succeeded; NI-IR01 verified. |
| NI-F10 tests/fixtures/new_identity/positive.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Separate-crate positive binary: exact nonzero payload, missing/nil complete errors, absent provenance, trait bounds and redacted Debug; zero stdout/stderr. |
| NI-F11 tests/fixtures/new_identity/response_literal.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Separate-crate negative rejected with E0451 and private identity-field obligation; no unrelated error code. |
| NI-F12 tests/fixtures/new_identity/response_default.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Separate-crate negative rejected with E0277 and NewIdentityResponse: Default obligation; no unrelated error code. |
| NI-F13 tests/fixtures/new_identity/response_mutation.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Separate-crate negative rejected with E0594 and cannot-assign obligation; no unrelated error code. |
| NI-F14 tests/fixtures/new_identity/raw_ulid_result.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Separate-crate negative requires both E0308 old caller result and E0271 incompatible implementation associated Response binding; NI-IR01 verified. |
| NI-F15 tests/fixtures/new_identity/response_copy.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Separate-crate negative rejected with E0277 and NewIdentityResponse: Copy obligation; no unrelated error code. |
| NI-F16 tests/fixtures/new_identity/response_hash.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Separate-crate negative rejected with E0277 and NewIdentityResponse: Hash obligation; no unrelated error code. |
| NI-F17 examples/gateway_usecase_composition.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Compiled and ran existing example; exact nonzero identity, canonical email and user assertions retained; approved teaching-layout exception only. |
| NI-F18 docs/gateway/new_identity/README.md | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Only three approved presentation/example edits; reverse comparison reproduces NI-D06 guide hash; actual Markdown example and matching Rust doctest pass. |
| NI-F19 docs/README.md | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Consumer index links implemented-unreleased guide and explicitly says 0.6.0 still returns bare ULID; local link/table review. |
| NI-F20 docs/kernel-catalog.md | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Actual source marker and Response/builder rows, migration and 0.6.0 distinction inspected; unrelated catalog entries preserved. |
| NI-F21 docs/testing.md | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Exact consumer/compiler/fixture homes and dual raw-ULID obligations documented; unchanged census; discovery passes before and after. |
| NI-F22 README.md | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Released install pin remains 0.6.0; unreleased API guide linked in shared seams/navigation; required section order retained. |
| NI-F23 CHANGELOG.md | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Unreleased breaking transition documented; historical 0.6.0 and earlier text byte-preserved. |
| NI-F24 Cargo.toml | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Only docs/**/*.toml and docs/**/*.svg include globs added; version/dependencies unchanged; all five package artifacts listed. |
| NI-F25 Cargo.lock | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Cargo.lock byte-identical, root 0.6.0 and existing dependency resolution retained. |
| NI-F26 src/gateway/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Shared Gateway source byte-identical; existing declaration retained; full tests pass. |
| NI-F27 src/response/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | ResponseFuture source byte-identical; existing boxed Send Result future compiled through async public test. |
| NI-F28 src/ulid/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | ULID source byte-identical; nil and numeric semantics retained; full existing ULID suite passes. |
| NI-F29 src/error/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Error source byte-identical; no new kind/mapping; existing suites plus full outward/provenance equality cases pass. |
| NI-F30 src/gateway/new_identity/tests/value/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Not required: retained input, documentation/configuration, or private declaration-only test barrel | Applicable docs/consumer guidance inspected; no new undocumented public contract | Private declaration/re-export-only test barrel; included under both test parents; no normal library export. |
| NI-F31 src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Test-only synchronous typed-outcome fixture in dedicated home; ordinary constructor and clone execution; both companion cases pass twice. |
| NI-F32 src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Two focused ordinary-interface companion cases pass in library and integration crates; repeat success and complete Error/provenance. |
| NI-F33 src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Test-only asynchronous fixture in dedicated home; owned ready boxed Send future; both companion cases pass twice. |
| NI-F34 src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | same exact path | yes | Kernel OSS, parent NI-GW; retained foundations keep their owner | Conforming, actual manifest annotation row | Applicable docs/consumer guidance inspected; no new undocumented public contract | Two focused async ordinary-interface companion cases pass in both test crates; repeat success and complete Error/provenance. |

## Source-layout Implementation Review

The [manifest actual comparison](source-layout-manifest.md#planned-to-actual-comparison)
is the single path-comparison authority. Rows below are attributed read-only
assessment joins; no second editable path result is created. Every required and
forbidden responsibility, actual public/restricted exposure and companion was
inspected, including fixture builds in two distinct test-crate contexts.

| Layout ID | Planned path | Actual path | Operation completed | Required contents present | Forbidden contents absent | Test companion correct | Public surface correct | Layout comparison result | Deviation or disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-F01 | src/gateway/new_identity/mod.rs | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | yes, NI-F04 | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F02 | src/gateway/new_identity/seam.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | yes, NI-F04 | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F03 | src/gateway/new_identity/response/mod.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | yes, NI-F05 | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F04 | src/gateway/new_identity/tests.rs | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F05 | src/gateway/new_identity/response/tests.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F06 | src/gateway/identity/mod.rs | same exact path | retain | yes; artifact assessment above | yes within scoped responsibility | yes, NI-F07 | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F07 | src/gateway/identity/tests.rs | same exact path | retain | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F08 | tests/new_identity_consumer.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F09 | tests/new_identity_compile.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F10 | tests/fixtures/new_identity/positive.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F11 | tests/fixtures/new_identity/response_literal.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F12 | tests/fixtures/new_identity/response_default.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F13 | tests/fixtures/new_identity/response_mutation.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F14 | tests/fixtures/new_identity/raw_ulid_result.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F15 | tests/fixtures/new_identity/response_copy.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F16 | tests/fixtures/new_identity/response_hash.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F17 | examples/gateway_usecase_composition.rs | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | NI-D07 approved teaching exception retained |
| NI-F18 | docs/gateway/new_identity/README.md | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F19 | docs/README.md | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F20 | docs/kernel-catalog.md | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F21 | docs/testing.md | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F22 | README.md | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F23 | CHANGELOG.md | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F24 | Cargo.toml | same exact path | modify | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F25 | Cargo.lock | same exact path | retain | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F26 | src/gateway/mod.rs | same exact path | retain | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F27 | src/response/mod.rs | same exact path | retain | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F28 | src/ulid/mod.rs | same exact path | retain | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F29 | src/error/mod.rs | same exact path | retain | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F30 | src/gateway/new_identity/tests/value/mod.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F31 | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | yes, NI-F32 | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F32 | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F33 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | yes, NI-F34 | yes; actual private/restricted/public routes inspected | manifest: matches | none |
| NI-F34 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | same exact path | create | yes; artifact assessment above | yes within scoped responsibility | not required for this declaration/test/doc/configuration/retained role | yes; actual private/restricted/public routes inspected | manifest: matches | none |

```text
Source-tree inspection command/tool: git ls-files --cached --others --exclude-standard;
  direct reads and 34-file hash comparison (verification.json)
Actual tree output: source-layout-manifest.md, actual file/directory/module tables
Comparison method: exact path, owner, source contents, wiring, visibility and annotations
Missing paths: none
Unexpected changed source paths: none
Misplaced/combined responsibilities: none beyond approved NI-F17 teaching layout
Approved deviations: NI-F17 teaching-example structural exception, NI-D07
```

## Target implementation review

All 18 blueprint targets are assessed here exactly once for the bounded
kernel-new-identity-rust scope. There is no separate editable target owner,
platform target or implementation-specification target. Directory/test/example
mapping alone was not used as proof. NI-T12 and NI-T17/18 have the explicit
source/document review methods required by their contract. No execution of an
external Driver is inferred from them.

| Governing contract ID and exact version | Target ID | Target kind | Target layer | Platform applicability | Source artifact | Test or review evidence | Target status | Target disposition | Finding or rationale |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| kernel-new-identity-gw@0.1.0 | NI-T01 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05/10 | All three empty entry points produce exact missing Error and absent provenance; positive external binary also asserts complete Error. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T02 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05/10 | Nil finalization produces exact nil Error, no Response and absent provenance; independent test and positive binary. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T03 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05/10 | Independent min/max/zero-timestamp nonzero vectors preserved exactly; source only rejects numeric zero. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T04 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05 | Nil-to-valid, valid-to-nil and valid-to-valid tests; source setter only replaces, no validation/fallback. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T05 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05 | Separate empty/nil/valid clone tests; clone replacement preserves original candidate; no shared state. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T06 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05 | Clone complete equality and distinct payload inequality tests; derived Eq over sole ULID. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T07 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F02/04/08/17/31/32 | Real marker/shared trait invocation, Box and Arc object dispatch; finalized success assertions and example run. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T08 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F02/04/08/33/34 | Real async marker and existing ResponseFuture; explicit Send bound, ready future completion with exact Response. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T09 | path | blueprint | not platform-specific; evidence on stated macOS host only | NI-F02/04/08/31–34 | Sync/async outward Kind/Audience/message assertions retain Result; exact complete Error/current+origin provenance equality, repeated fixture outcomes. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T10 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05/09/11–13 | Private fields and single finalization path inspected; literal, Default and mutation rejected for expected boundary codes; no unchecked conversion. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T11 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05/08–10/12/15/16 | Exact fixed redacted Debug in all builder states; approved positive trait bounds; Default/Copy/Hash forbidden checks; source has no additional unapproved traits. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T12 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03 | Direct inspection: Option collection/take, typed numeric zero comparison, existing Error construction, immutable response; no generator/parser/clock/entropy/I/O/persistence/sequence operation. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T13 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F02/03/08/24–29 | Imports reuse exact canonical types; existing roles/future/Value/Error unchanged; only include globs added, dependency graph and lock unchanged. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T14 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F06/07/23/25–29 | Seven retained paths byte-identical; legacy two tests and full 574-test baseline pass; historical release sections unchanged; no unrelated changed path. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T15 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F02/09/14/17–23 | Same two marker paths changed explicitly, no adapter/duplicate seam; guide/catalog/Unreleased migration; E0308 caller and E0271 associated-binding controls pass after NI-IR01. | reviewed | realized | NI-IR01 corrected and reverified; no residual |
| kernel-new-identity-gw@0.1.0 | NI-T16 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F03/05/08/13 | Public accessor returns immutable &ULID; modifying copied Value leaves Response intact; mutation rejected; Response/Builder/objects pass Send+Sync bounds. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T17 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F18 and unchanged blueprint | Document fidelity inspection: pre-lock time validation, synchronized candidate/finalize/commit, failure-before-commit and cancellation limits preserved; no Driver source/qualification claimed. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |
| kernel-new-identity-gw@0.1.0 | NI-T18 | invariant | blueprint | not platform-specific; evidence on stated macOS host only | NI-F18–24 and package | Working source explicitly unreleased; 0.6.0 still raw ULID; no future tag selected; no freshness/uniqueness/resource/persistence/network-delivery assertion; scoped source review distinct from qualification. | reviewed | realized | Required bounded claim verified; external behavior excluded by contract |

## Source-test annotation review

Applied the exact detailed checklist identified above: Governed artifact
identification, Annotation validity, Verification-target validity, Source-test
review, Test Isolation and Setup, Error-contract Implementation Review, Human or
tool reverse lookup and Final review result. Value Implementation Review is not
applicable: Response/builder are parent-owned support, not a new Value blueprint.
Driver Implementation Review and combined Driver joins are not applicable: no
production Driver or native platform contract. Parent Usecase/Handler fields are
not applicable. Reverse lookup is derived from direct source annotations and
actual review evidence, not added to blueprint metadata. No upstream product
analysis or qualification claim is made beyond the approved local contract.

Each function below has its own directly attached exact blueprint/version, type,
controlled test role, direct targets, Layout and size. Module annotations do not
substitute for function annotations. Seven compiler binary fixtures annotate the
smallest governed file artifact; their meaning includes intended compile rejection.
Names follow the synchronous/asynchronous success/error convention. Assertions
use ordinary public interfaces and explicit imports; no private validation helper,
private fixture field, unwrap or wildcard import supplies the result. Error
assertions retain the Result and check exact outer classification/message plus
typed provenance absence or complete equality. The pinned framework's lack of
provenance macros is documented at the actual test modules; no replacement Error
or uncontrolled metadata is invented.

| Test ID | Source function or smallest governed artifact | Governing blueprint/specification and version | Required target IDs | Annotation directly present | Test size present | Result | Finding |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NI-ST01 | src/gateway/new_identity/tests.rs:30 — execute_returns_new_identity_success | kernel-new-identity-gw@0.1.0 | NI-T07, NI-T13 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST02 | src/gateway/new_identity/tests.rs:49 — trait_object_execute_returns_new_identity_success | kernel-new-identity-gw@0.1.0 | NI-T07, NI-T13 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST03 | src/gateway/new_identity/tests.rs:69 — execute_returns_new_identity_success_async | kernel-new-identity-gw@0.1.0 | NI-T08, NI-T13 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST04 | src/gateway/new_identity/tests.rs:90 — preserves_provenance_error | kernel-new-identity-gw@0.1.0 | NI-T09 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST05 | src/gateway/new_identity/tests.rs:133 — preserves_provenance_error_async | kernel-new-identity-gw@0.1.0 | NI-T09 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST06 | src/gateway/new_identity/response/tests.rs:20 — builder_entry_points_reject_missing_identity_error | kernel-new-identity-gw@0.1.0 | NI-T01 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST07 | src/gateway/new_identity/response/tests.rs:51 — nil_identity_error | kernel-new-identity-gw@0.1.0 | NI-T02 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST08 | src/gateway/new_identity/response/tests.rs:78 — nonzero_boundaries_preserved_success | kernel-new-identity-gw@0.1.0 | NI-T03 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST09 | src/gateway/new_identity/response/tests.rs:101 — later_valid_candidate_replaces_nil_success | kernel-new-identity-gw@0.1.0 | NI-T04 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST10 | src/gateway/new_identity/response/tests.rs:119 — later_nil_candidate_replaces_valid_error | kernel-new-identity-gw@0.1.0 | NI-T04 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST11 | src/gateway/new_identity/response/tests.rs:147 — later_valid_candidate_replaces_valid_success | kernel-new-identity-gw@0.1.0 | NI-T04 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST12 | src/gateway/new_identity/response/tests.rs:165 — cloned_empty_builder_error | kernel-new-identity-gw@0.1.0 | NI-T05 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST13 | src/gateway/new_identity/response/tests.rs:193 — cloned_nil_builder_error | kernel-new-identity-gw@0.1.0 | NI-T05 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST14 | src/gateway/new_identity/response/tests.rs:221 — cloned_valid_builder_is_independent_success | kernel-new-identity-gw@0.1.0 | NI-T05 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST15 | src/gateway/new_identity/response/tests.rs:239 — response_clone_preserves_equality_success | kernel-new-identity-gw@0.1.0 | NI-T06 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST16 | src/gateway/new_identity/response/tests.rs:259 — distinct_response_values_are_unequal_success | kernel-new-identity-gw@0.1.0 | NI-T06 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST17 | src/gateway/new_identity/response/tests.rs:280 — response_debug_redacted_success | kernel-new-identity-gw@0.1.0 | NI-T11 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST18 | src/gateway/new_identity/response/tests.rs:297 — builder_debug_redacted_in_each_state_success | kernel-new-identity-gw@0.1.0 | NI-T11 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST19 | src/gateway/new_identity/response/tests.rs:319 — copied_identity_cannot_mutate_response_success | kernel-new-identity-gw@0.1.0 | NI-T16 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST20 | tests/new_identity_consumer.rs:34 — public_response_dispatch_success | kernel-new-identity-gw@0.1.0 | NI-T07, NI-T13 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST21 | tests/new_identity_consumer.rs:55 — public_response_dispatch_success_async | kernel-new-identity-gw@0.1.0 | NI-T08, NI-T13 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST22 | tests/new_identity_consumer.rs:79 — public_error_passthrough_error | kernel-new-identity-gw@0.1.0 | NI-T09, NI-T13 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST23 | tests/new_identity_consumer.rs:122 — public_error_passthrough_error_async | kernel-new-identity-gw@0.1.0 | NI-T09, NI-T13 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST24 | tests/new_identity_consumer.rs:167 — public_response_bounds_success | kernel-new-identity-gw@0.1.0 | NI-T11, NI-T16 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST25 | tests/new_identity_compile.rs:71 — public_new_identity_compiler_contract_success | kernel-new-identity-gw@0.1.0 | NI-T10, NI-T11, NI-T15 | yes; test function | MD | annotation conforms; named execution passed | none |
| NI-ST26 | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs:20 — configured_response_is_repeatable_success | kernel-new-identity-gw@0.1.0 | NI-T07 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST27 | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs:41 — configured_failure_preserved_error | kernel-new-identity-gw@0.1.0 | NI-T09 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST28 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs:21 — configured_response_is_repeatable_success_async | kernel-new-identity-gw@0.1.0 | NI-T08 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST29 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs:44 — configured_failure_preserved_error_async | kernel-new-identity-gw@0.1.0 | NI-T09 | yes; test function | SM | annotation conforms; named execution passed | none |
| NI-ST30 | tests/fixtures/new_identity/positive.rs — governed fixture file | kernel-new-identity-gw@0.1.0 | NI-T01, NI-T02, NI-T03, NI-T11, NI-T13 | yes; smallest fixture artifact | SM | annotation conforms; Separate-crate positive binary: exact nonzero payload, missing/nil complete errors, absent provenance, trait bounds and redacted Debug; zero stdout/stderr. | none |
| NI-ST31 | tests/fixtures/new_identity/response_literal.rs — governed fixture file | kernel-new-identity-gw@0.1.0 | NI-T10 | yes; smallest fixture artifact | SM | annotation conforms; Separate-crate negative rejected with E0451 and private identity-field obligation; no unrelated error code. | none |
| NI-ST32 | tests/fixtures/new_identity/response_default.rs — governed fixture file | kernel-new-identity-gw@0.1.0 | NI-T10, NI-T11 | yes; smallest fixture artifact | SM | annotation conforms; Separate-crate negative rejected with E0277 and NewIdentityResponse: Default obligation; no unrelated error code. | none |
| NI-ST33 | tests/fixtures/new_identity/response_mutation.rs — governed fixture file | kernel-new-identity-gw@0.1.0 | NI-T10, NI-T16 | yes; smallest fixture artifact | SM | annotation conforms; Separate-crate negative rejected with E0594 and cannot-assign obligation; no unrelated error code. | none |
| NI-ST34 | tests/fixtures/new_identity/raw_ulid_result.rs — governed fixture file | kernel-new-identity-gw@0.1.0 | NI-T15 | yes; smallest fixture artifact | SM | annotation conforms; Separate-crate negative requires both E0308 old caller result and E0271 incompatible implementation associated Response binding; NI-IR01 verified. | NI-IR01 corrected/verified |
| NI-ST35 | tests/fixtures/new_identity/response_copy.rs — governed fixture file | kernel-new-identity-gw@0.1.0 | NI-T11 | yes; smallest fixture artifact | SM | annotation conforms; Separate-crate negative rejected with E0277 and NewIdentityResponse: Copy obligation; no unrelated error code. | none |
| NI-ST36 | tests/fixtures/new_identity/response_hash.rs — governed fixture file | kernel-new-identity-gw@0.1.0 | NI-T11 | yes; smallest fixture artifact | SM | annotation conforms; Separate-crate negative rejected with E0277 and NewIdentityResponse: Hash obligation; no unrelated error code. | none |

## Review criteria

- [x] The implementation realizes the exact governing blueprint and specification versions.
- [x] The source role is approved and correctly applied.
- [x] All expected source artifacts are present.
- [x] The planned source-layout manifest is linked and uses the applicable
      language module organization specification.
- [x] Every component-family decision in the manifest is complete and has
      evidence or a reason for non-applicability.
- [x] Every planned source directory and file is present or has an approved
      disposition.
- [x] No unexpected directory or file introduces an unreviewed responsibility.
- [x] Seam, realization, request, response, Value Object, Entity, Strategy,
      Handler, Gateway Driver, Gateway Protocol, I/O Driver, I/O Protocol,
      I/O Adapter, Client Driver, Application boundary, composition, registration,
      barrel, and test roles remain correctly separated when applicable.
- [x] The realized tree follows the selected canonical source-layout recipe,
      or every deviation has an approved structural exception.
- [x] Every executable module has its required test companion.
- [x] Barrel-only modules contain no hidden executable behavior.
- [x] Flat-file exceptions satisfy the applicable language specification.
- [x] Public and restricted symbols, scopes and re-exports match the planned
      source surface and applicable language visibility rules; actual consumer
      routes and any approved exception are substantiated.
- [x] Missing, unexpected, misplaced, combined, or structurally non-conforming
      paths are recorded as findings with an owner and disposition.
- [x] Every Layout ID is linked to a target, test, acceptance record, or
      approved exclusion.
- [x] Source annotations identify the correct blueprint/specification, role, and targets.
- [x] Source-test annotation review above covers every enumerated actual test
      with the selected checklist's applicable checks, evidence and findings.
- [x] Component-record direct mappings match the inspected annotations; derived
      Gateway Driver joins remain explicitly review-owned and resolve actual evidence.
- [x] Missing or stale source annotations are recorded as findings that block full realization.
- [x] Public APIs and language-specific documentation obligations are satisfied.
- [x] For selected consumer interfaces, the implementation-stage
      [shared documentation review](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/guides/consumer-interface-documentation-guide.md#shared-review-questions)
      reconciles actual parsing, help/reference output, serialization/status behavior
      and generated artifacts with exact approved guides/bindings and contracts.
      Record actual evidence and owner-resolved discrepancies here; source tests
      and schema validation do not supply composed qualification or publication.
- [x] Every target maps to a source test or an explicitly justified review-only treatment under its governing verification contract.
- [x] Tests verify one core logical path, invariant, or bounded outcome unless a
      same-boundary exception is documented. Rust tests satisfy Rust06's
      Verification scope at the exact revision in Governing references, including
      production-interface access, construction and explicit imports; a
      same-boundary test-grouping exception never permits private access.
      Composed evidence identifies the actual child contract/version,
      implementation/source state, parent binding and bounded contribution.
      Required parent execution and targets remain covered; child success alone
      does not establish parent coverage. Use the existing target evidence and
      rationale fields, leaving an affected conclusion inconclusive when
      necessary evidence is missing.
- [x] Error tests verify their actual contract. Tests checking Kernel errors
      verify applicable Kind, Audience, meaning, message and outcome; Gateway Driver
      local-only tests verify their local error without invented Kernel conversion.
- [x] For a Usecase consuming a Gateway, apply Gateway response correspondence
      from the exact Usecase requirements revision in Governing references.
      Inspect independent invocation-local expectations, actual returned facts,
      the contract-defined comparisons before dependent use, and the safe System
      failure. Applicable Rust realizations use Rust01's mismatch mapping and
      verification rule. Meaningful ordinary-interface tests establish matching
      and constructible mismatch outcomes and prevented dependent success effects.
      Supported non-applicability remains distinct from unverified required
      behavior; neither field validity nor a passing Gateway suite proves this
      Usecase's correspondence checks. Record evidence in the existing target
      assessment rather than a second acceptance table.
- [x] Implementation-specific paths remain separate from parent blueprint paths.
- [x] Source tests remain separate from qualification tests.
- [x] State, lifecycle, concurrency, cleanup, and platform rules are satisfied where applicable.
- [x] An Orchestration Usecase's retained dependencies are limited to governed
  Gateway seam references, approved stable injected child Usecase seam
  dependencies, and declared parent-owned typed Usecase Event Handler
  dependencies. Declared Handlers are required at builder finalization; no
  request, response, result, event, or aggregation state is retained.
- [x] When Usecase-event delivery is in scope, the direct boundary-specific
  event Handler receives the finalized event, performs the bounded boundary
  action, maps boundary failures to Kernel `Error`, and retains only approved
  output resources.
- [x] When the Handler input mode is `dedicated-event`, the mandatory
  parent-owned event Value blueprint is present and the realized source uses
  that finalized Value; `direct-response` Handlers have no event Value home.
- [x] No separate observer or delegation seam is being treated as an active
  architectural component.
- [x] Application construction and injection match the governing orchestration
  blueprint.
- [x] The direct and indirect composition graph is acyclic, bounded, and
  compatible with the declared sync/async execution model.
- [x] Orchestration tests or review evidence verify child count/order,
  continuation, aggregation, Usecase-event delivery and event-delivery failure
  when applicable, repeated invocation, and concurrency when the seam permits
  it.
- [x] Usecase and Gateway seams remain separate from their implementations.
- [x] No forbidden request-coupled, per-call, mutable-result, or process state is retained.
- [x] Each actionable finding identifies its owner, required correction/decision,
      resolution condition and applicable Work Package approval where needed. Actual
      correction/re-review evidence establishes its conclusion under Findings;
      no task completion flag substitutes for that evidence.

## Driver and platform review

For every component review, apply these checks within the declared scope:

- [x] Exact governing component blueprint and applicable Realization Specification versions are identified.
- [x] Every applicable parent, implementation, and platform target is assessed locally or linked to its selected authoritative target review.
- [x] Untested or excluded targets have explicit reasons and governing treatment.
- [x] Evidence supports each claimed platform within the declared scope.
- [x] Relevant language, library, execution-environment, filesystem, shell,
      process, cleanup, and concurrency assumptions are recorded in the
      referenced contract or Findings when they affect behavior or verification.

For Gateway and I/O Driver realizations, also verify:

- [x] Actual verified-value construction uses the mandatory builder without
      bypass; required defaults, rejection and access invariants are tested.
- [x] Selected DriverError types, qualified names and any shared technical
      support preserve realization ownership and dependency direction.
- [x] Detection, phase/context classification, outward mapping and applicable
      admission/emission behavior have meaningful evidence at their owners.
      Converter tests alone do not prove boundary behavior; approved message
      classifications and safe exposure are preserved.
- [x] Restricted callable documentation and source homes follow the applicable
      Rust rules. Legitimate infallible/no-local-error cases have recorded
      non-applicability, not invented types or failures.

Apply the [Driver-local requirements](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/6-requirements/04-construction-requirements.md#driver-local-verified-construction-and-failures)
without changing the review triad or acceptance authority.

For Gateway Driver realizations, also verify:

- [x] Exact Gateway and Gateway Driver blueprint versions are identified.
- [x] The [dependency-responsibility review](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/04-gateway-drivers.md#dependency-responsibility-review)
      is applied to actual invocation, result and release/abort paths against the
      approved allocation and supported assumptions. Identify unnecessary internal
      management as well as missing required caller obligations; reuse exact-scope
      earlier evidence only where still applicable. Record source/test evidence,
      findings and limits in this existing review. Missing necessary evidence
      makes the affected conclusion inconclusive; no contract or approval is
      weakened through a source-only correction.
- [x] Gateway response and Kernel Error boundaries are preserved.
- [x] [Test isolation](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/06-testing.md#gateway-driver-test-isolation)
      is demonstrated in actual algorithms, adapters and tests: no executable
      production test intervention, private-helper access or test-only visibility.
      Extracted contracts have real consumers and ordinary construction binding;
      object lifetimes preserve state rules and ordinary production defaults.
- [x] Evidence identifies real implementations, substitutions and binding/call
      paths. Required injections, stop behavior, fixture isolation/cleanup and
      applicable short-return/panic oracles are substantiated. Joined claims have
      every necessary constituent; missing required evidence is inconclusive.
      Controlled handling is not native occurrence or default-binding proof.
- [x] For material platform mechanics, each distinct exposed operation has its
      own contract, separate implementation home and focused tests under the
      [platform-mechanics rule](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/04-gateway-drivers.md#platform-mechanics-and-shared-adaptation-logic).
      A general layout exception or forwarding-only wrappers over a combined
      multi-operation implementation do not satisfy this requirement.
- [x] Actual resource-family binding, instance/temporal preconditions, operation
      order, failure precedence and cleanup have integrated evidence in addition
      to focused operation tests. Target selection and unsupported-target scope
      preserve the declared capability and package-consumer contracts.
- [x] Scripted algorithm, native operation, integrated boundary and applicable
      qualification claims have distinct supporting evidence. Verify execution
      of subprocess cases and the conditions claimed by fault/race fixtures.
      Fake-only, compilation-only or zero-matched-test evidence cannot establish
      native support. Required missing evidence makes the affected conclusion
      inconclusive, not passing with a limitation. Record true non-applicability.

For other component types, mark only the Gateway Driver checks not applicable
with a reason. I/O Drivers and Client Drivers retain their own governing
boundary contracts. Platform checks apply to any component with platform
claims; record a rationale for any non-applicable check rather than excluding
the entire section based on component type.


### Applied criteria and conditional non-applicability

Checked conditional questions above mean assessed, not that excluded components
were implemented. Exact applicability and observations:

- Response/Gateway/module/annotation/error checks apply and are evidenced by the
  artifact, target and source-test assessments above. Every executable new object
  module has its companion. Declaration barrels/leaves contain no hidden behavior.
  The eight pre-existing example structs and local seam retain the explicitly
  approved NI-D07 teaching exception; no new production exception is inferred.
- Consumer shared review: actual public paths/methods, builder delegation,
  missing/nil results, redacted formatting, working-source availability, package
  metadata and rendered/source diagram links agree with the guide. There is no
  command parsing, HTTP help/status/serialization or generated protocol binding.
  The guide Markdown and matching source doctest execute against this library.
- Rust06 core outcomes are split by failure/state change. Boundary vectors share
  one nonzero preservation outcome; the three empty entry points share the exact
  same missing outcome. The MD compiler suite has the explicit approved shared
  positive-control exception, with individually asserted negatives. Helpers are
  limited to deterministic ready-future execution and compiler setup/execution;
  they access no private production state. Test-only configured Result state is
  a synthetic substitution, not retained production invocation state.
- No owned Usecase is introduced or changed. Gateway response correspondence has
  no supplied independent caller identity to compare in this no-input contract;
  actual non-nil finalization and exact Value access are verified. The retained
  teaching Usecase explicitly makes no complete production conformance claim.
  No parent orchestration, child Usecase graph, Application registration, Handler,
  event mode, event delivery, continuation or aggregation is applicable. Thus
  those conditional questions do not create new components or test obligations.
- No production Gateway/I/O/Client Driver, DriverError, native protocol/operation,
  converter, resource acquisition/release, platform-mechanics contract, fault/race
  injection or default native binding is added. All Driver-only questions are
  not applicable for that reason. Fixtures do not prove native occurrence,
  generator state, synchronization, time observation, entropy, cancellation,
  commit behavior or delivery. NI-T17 is documentation fidelity only.
- No shared mutable production state/lifecycle/cleanup exists in the new support
  object. Compiler subprocess verification uses finite deterministic local Cargo
  invocations, an isolated target workspace and cleanup after success or unwind.
  Its independently generated lock does not replace the unchanged root lock.
  Paths with spaces are escaped as TOML data; no shell interpolation is used.
  Verification assumes installed Rust/Cargo and cached existing dependencies.
  Explicit fixture rustfmt supplements Cargo discovery. Cross-platform execution
  is untested and unclaimed; no platform-native feature is introduced.

## Verification performed

Actual 2026-10-23 commands and complete output/input hashes are in
[verification.json](verification.json). Full checks below were run after NI-IR01's
F09/F14 test correction. Earlier passing results alone were not reused as proof
of that correction. No commit, stage, push, tag, install or dependency/version
change occurred. `CARGO_INCREMENTAL=0` avoids a filesystem hardlink-cache warning
observed in initial discovery; this changes caching, not source or dependencies.

| Command/procedure | Actual result and limit |
| --- | --- |
| cargo fmt --all --check | Passed |
| cargo clippy --all-targets --locked --offline -- -D warnings | Passed |
| cargo test --all-targets --locked --offline | Passed: 574 Rust tests; expected compiler negatives asserted inside passing harness |
| cargo test --doc --locked --offline | Passed: 63 doctests |
| cargo check --examples --locked --offline | Passed |
| cargo build --release --locked --offline | Passed; not release authorization |
| cargo doc --no-deps --locked --offline | Passed; no warning observed in this run |
| python3 tools/test-layout/verify_test_coverage_baseline.py | Before additions: 544 Rust/62 doctests; after final change: 574 Rust/63 doctests; guarded Python census 18 unchanged |
| cargo test --lib gateway::new_identity:: --locked --offline | All 23 expected named cases passed, not zero-test selection |
| cargo test --test new_identity_consumer --locked --offline | Nine passed: five public cases plus four shared fixture companions |
| cargo test --test new_identity_compile --locked --offline | One bounded MD suite passed; actual-library positive binary silent, six intended negatives individually checked |
| cargo test --lib gateway::identity:: --locked --offline | Both legacy cases passed, legacy source/tests unchanged |
| cargo run --example gateway_usecase_composition --locked --offline | Passed retained exact identity/email/user assertions; source example evidence only |
| rustfmt --edition 2024 --check tests/fixtures/new_identity/*.rs | All seven compiler fixture files passed |
| rustdoc --test docs/gateway/new_identity/README.md --edition 2024 --extern kernel_oss=actual-built-rlib -L dependency=target/debug/deps | One actual guide Markdown example passed; exact resolved rlib command retained in output |
| cargo package --list --allow-dirty --locked --offline | All five blueprint/package artifacts included; delivery records excluded; not publication |
| Exact change/preservation inspection | 27 changed paths exactly equal approved operations; seven retained paths and other four approved package artifacts unchanged; guide reverse proof matches NI-D06 input |

Source evidence remains distinct from the separate NI-Q01/02/03 qualification
runs, now documented separately in 09 after component acceptance. Local links, Markdown tables/fences, whitespace,
approval/package hashes, current-state mirrors and untracked artifacts are
checked again before presenting this review; those record-only checks supplement
rather than replace the actual source/test evidence above.

## Qualification boundary

[09 qualification](../../09-qualification.md) selects three bounded external Rust
consumer cases. The user subsequently accepted the component and those cases
ran separately, passed and were accepted at 09. Bounded closure is recorded
at 10. This source review does not supply those separate decisions/results.
No Application, Identity production Driver, facade/framework graph, protocol,
product issuance, network receipt or release qualification is established here.
There is no I/O Driver qualification in this component. The review cannot accept
an external owner's component, change Standards or select a new crate release.

## Findings

| Finding ID | Description | Severity | Affected target or artifact | Required action | Owner | Resolution condition | Governing decision or acceptance condition | Verification evidence and conclusion | Approved residual treatment |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-IR01 | Initial raw-ULID compiler fixture rejected the old caller return type but did not explicitly check an implementation's incompatible associated Response binding, required by the approved guide's Verification boundary. | Low: source-verification omission, no runtime defect | NI-T15; NI-F09/NI-F14; documentation NI-F21 | Add generic associated-binding rejection to the same fixture, retaining old caller rejection; require both intended diagnostic codes/obligations and rerun affected/full verification | Kernel OSS implementation owner under NI-TASK04 | Both E0308 and E0271 checked against actual library; no irrelevant failure; current full baseline passes | Direct test correction within NI-D08; no API, layout, dependency, target or design change; component acceptance remains separate | Actual F14 generic constraint is incompatible with NewIdentityGW; F09 asserts both codes and obligations and forbids others; compiler-final and final all-targets passed, followed by lint/doc/build/discovery checks. Corrected and verified; no unresolved finding. | None; no residual work |

## Review status and result

- Review status: `completed`.
- Review result: `realized` for this exact bounded source scope.
- Review disposition: `accepted` for the agent Implementation Review.

All 18 required target assessments are reviewed/realized; no actionable source
finding remains unresolved. Component acceptance is **recorded**, owned only by
[acceptance-record.md](acceptance-record.md). This conclusion does not supply
that human decision or completion of later qualification/closure tasks; the
subsequent user acceptance is recorded only at its linked owner.

Reviewer: Codex, fresh evidence-based source review by implementation agent.
Approval date: review conclusion 2026-10-23; no independent human approval claimed.
Acceptance record: [NI-GW](acceptance-record.md), accepted by the user after this source review.
Verification outputs: [exact input identities and complete command output](verification.json).
Residual follow-up: no source finding. Qualification acceptance and bounded
closure are separately recorded at 09 and 10. Future release/downstream work
remains separately scoped in Work Package section 14.
