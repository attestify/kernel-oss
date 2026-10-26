# NI-GW Component Acceptance Record

The user accepted the bounded NI-GW result on 2026-10-23 after the corrected
acceptance-package review. This is the sole component-acceptance authority.
Source review and source tests remain distinct from this human decision and
from the later qualification and closure decisions.

## Acceptance identity

```text
component_id: NI-GW
component_name: Kernel New Identity Gateway and parent-owned Response
usecase_classification: not applicable (Kernel Gateway boundary)
governing_blueprint_id: kernel-new-identity-gw
governing_blueprint_version: 0.1.0
implementation_specification_id: not required; readiness assessment in 06
implementation_specification_version: not applicable
blueprint_package_manifest: ../../03-blueprint-package.md
acceptance_status: accepted
component_disposition: realized
```

## Acceptance record

The following fields apply separately to every Layout row and every target row
below. The actual results below are individually attributed to the one source review;
a grouped task completion flag is not an acceptance decision.

| Field | Value |
| --- | --- |
| Artifact or target | Individually enumerated below; exact paths in linked manifest |
| Operation performed | Actual create/modify/retain operations individually compared below |
| Command, review, or verification source | Actual canonical Implementation Review and verification.json input/output |
| Result | Source verification passed; all 18 targets reviewed/realized by source review; human component acceptance recorded below |
| Reviewer | Codex inspected source/evidence; user supplied component-owner acceptance below |
| Date | Source review and actual owner acceptance 2026-10-23 |
| Standards SHA | f0b884af3e3a68218c8dafaddd8a244eba6532bf |
| Linked output | verification.json and source-realization-review.md; readiness baseline remains separate |
| Residual findings or follow-up | NI-D07/08 approved; NI-IR01 corrected/verified; actual owner acceptance recorded below; external release/downstream boundaries unchanged |

### Individual artifact boundaries

| Layout ID | Exact path | Planned operation | Governing targets | Result/evidence | Acceptance |
| --- | --- | --- | --- | --- | --- |
| NI-F01 | src/gateway/new_identity/mod.rs | modify | NI-T07–NI-T15 | Declaration/re-export-only barrel; four public names and private leaves; external consumer/compiler success. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F02 | src/gateway/new_identity/seam.rs | create | NI-T07–NI-T09, NI-T13, NI-T15 | Exact empty marker declarations fixing NewIdentityResponse over existing no-input roles; sync/async dispatch and Error tests. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F03 | src/gateway/new_identity/response/mod.rs | create | NI-T01–NI-T06, NI-T10–NI-T13, NI-T16 | Inspected one-field immutable Response, private Option builder, presence-before-nil validation, exact Errors and manual redacted Debug; 14 unit cases and doctest. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F04 | src/gateway/new_identity/tests.rs | modify | NI-T07–NI-T09, NI-T13 | All five marker cases discovered/passed; three former behaviors preserved with exact approved async rename; two added provenance cases. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F05 | src/gateway/new_identity/response/tests.rs | create | NI-T01–NI-T06, NI-T10, NI-T11, NI-T16 | All 14 ordinary-interface Response cases discovered/passed; errors, boundary vectors, replacement, clones, equality, redaction and copied access. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F06 | src/gateway/identity/mod.rs | retain | NI-T14 | Byte-identical to pre-implementation input; legacy raw-ULID signature/deprecation retained; two legacy tests passed. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F07 | src/gateway/identity/tests.rs | retain | NI-T14 | Byte-identical legacy tests; generate_success and clone_box_success discovered/passed. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F08 | tests/new_identity_consumer.rs | create | NI-T07–NI-T09, NI-T11, NI-T13, NI-T16 | Five public cases plus four reused fixture companions discovered/passed in external test crate; real types, markers and Send future. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F09 | tests/new_identity_compile.rs | create | NI-T10, NI-T11, NI-T15 | Positive actual-library binary compiled/executed silently before six separately checked compiler negatives; cleanup succeeded; NI-IR01 verified. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F10 | tests/fixtures/new_identity/positive.rs | create | NI-T01, NI-T02, NI-T03, NI-T11, NI-T13 | Separate-crate positive binary: exact nonzero payload, missing/nil complete errors, absent provenance, trait bounds and redacted Debug; zero stdout/stderr. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F11 | tests/fixtures/new_identity/response_literal.rs | create | NI-T10 | Separate-crate negative rejected with E0451 and private identity-field obligation; no unrelated error code. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F12 | tests/fixtures/new_identity/response_default.rs | create | NI-T10, NI-T11 | Separate-crate negative rejected with E0277 and NewIdentityResponse: Default obligation; no unrelated error code. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F13 | tests/fixtures/new_identity/response_mutation.rs | create | NI-T10, NI-T16 | Separate-crate negative rejected with E0594 and cannot-assign obligation; no unrelated error code. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F14 | tests/fixtures/new_identity/raw_ulid_result.rs | create | NI-T15 | Separate-crate negative requires both E0308 old caller result and E0271 incompatible implementation associated Response binding; NI-IR01 verified. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F15 | tests/fixtures/new_identity/response_copy.rs | create | NI-T11 | Separate-crate negative rejected with E0277 and NewIdentityResponse: Copy obligation; no unrelated error code. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F16 | tests/fixtures/new_identity/response_hash.rs | create | NI-T11 | Separate-crate negative rejected with E0277 and NewIdentityResponse: Hash obligation; no unrelated error code. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F17 | examples/gateway_usecase_composition.rs | modify | NI-T07, NI-T15 | Compiled and ran existing example; exact nonzero identity, canonical email and user assertions retained; approved teaching-layout exception only. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F18 | docs/gateway/new_identity/README.md | modify | NI-T01–NI-T18 | Only three approved presentation/example edits; reverse comparison reproduces NI-D06 guide hash; actual Markdown example and matching Rust doctest pass. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F19 | docs/README.md | modify | NI-T15, NI-T18 | Consumer index links implemented-unreleased guide and explicitly says 0.6.0 still returns bare ULID; local link/table review. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F20 | docs/kernel-catalog.md | modify | NI-T13–NI-T15, NI-T18 | Actual source marker and Response/builder rows, migration and 0.6.0 distinction inspected; unrelated catalog entries preserved. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F21 | docs/testing.md | modify | NI-T10, NI-T14, NI-T15 | Exact consumer/compiler/fixture homes and dual raw-ULID obligations documented; unchanged census; discovery passes before and after. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F22 | README.md | modify | NI-T15, NI-T18 | Released install pin remains 0.6.0; unreleased API guide linked in shared seams/navigation; required section order retained. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F23 | CHANGELOG.md | modify | NI-T14, NI-T15, NI-T18 | Unreleased breaking transition documented; historical 0.6.0 and earlier text byte-preserved. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F24 | Cargo.toml | modify | NI-T13, NI-T18 | Only docs/**/*.toml and docs/**/*.svg include globs added; version/dependencies unchanged; all five package artifacts listed. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F25 | Cargo.lock | retain | NI-T13, NI-T14 | Cargo.lock byte-identical, root 0.6.0 and existing dependency resolution retained. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F26 | src/gateway/mod.rs | retain | NI-T13, NI-T14 | Shared Gateway source byte-identical; existing declaration retained; full tests pass. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F27 | src/response/mod.rs | retain | NI-T13, NI-T14 | ResponseFuture source byte-identical; existing boxed Send Result future compiled through async public test. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F28 | src/ulid/mod.rs | retain | NI-T13, NI-T14 | ULID source byte-identical; nil and numeric semantics retained; full existing ULID suite passes. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F29 | src/error/mod.rs | retain | NI-T13, NI-T14 | Error source byte-identical; no new kind/mapping; existing suites plus full outward/provenance equality cases pass. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F30 | src/gateway/new_identity/tests/value/mod.rs | create | NI-T07–NI-T09, NI-T13 | Private declaration/re-export-only test barrel; included under both test parents; no normal library export. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F31 | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | create | NI-T07, NI-T09, NI-T13 | Test-only synchronous typed-outcome fixture in dedicated home; ordinary constructor and clone execution; both companion cases pass twice. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F32 | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | create | NI-T07, NI-T09 | Two focused ordinary-interface companion cases pass in library and integration crates; repeat success and complete Error/provenance. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F33 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | create | NI-T08, NI-T09, NI-T13 | Test-only asynchronous fixture in dedicated home; owned ready boxed Send future; both companion cases pass twice. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |
| NI-F34 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | create | NI-T08, NI-T09 | Two focused async ordinary-interface companion cases pass in both test crates; repeat success and complete Error/provenance. Exact hash/result: verification.json; authoritative assessment: source-realization-review.md. | Accepted by user for the exact input state below |

Declaration/module joins NI-M01–NI-M11 and directory joins NI-DIR01–NI-DIR21
are verified individually in the source-layout manifest's actual comparison;
these are not extra independent components. Approved package files NI-PKG01–05
remain individually compared in 03, including generated SVG identity and inclusion.

The coherent core batch enumerated in the manifest's Dependency and execution
order joins module exposure, fixtures and required companions before verification.
Every Layout row above still requires its own result; a batch completion flag or
a successful command selecting zero tests cannot supply acceptance. Source results and actual owner acceptance are recorded here. The Error-case split adds no new obligation: it makes
the already required synchronous/asynchronous observations individually named.

### Individual target boundaries

| Target | Approved obligation | Planned method | Actual result/acceptance |
| --- | --- | --- | --- |
| NI-T01 | Empty builder rejects with exact missing error and absent provenance | Empty finalization test | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T01 reviewed/realized; human component acceptance recorded below |
| NI-T02 | Nil candidate rejects with exact nil error and absent provenance | Nil finalization test | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T02 reviewed/realized; human component acceptance recorded below |
| NI-T03 | Any nonzero candidate is stored unchanged, including numeric minimum/maximum and zero timestamp | Independent boundary vectors | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T03 reviewed/realized; human component acceptance recorded below |
| NI-T04 | Last setter replaces pending input; finalization validates only that candidate | Nil-to-valid and valid-to-nil cases | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T04 reviewed/realized; human component acceptance recorded below |
| NI-T05 | Builder clones preserve pending state and finalize independently | Empty/nil/valid builder clone cases | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T05 reviewed/realized; human component acceptance recorded below |
| NI-T06 | Response cloning preserves value equality; unequal identities remain unequal | Equal/different finalized values | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T06 reviewed/realized; human component acceptance recorded below |
| NI-T07 | Synchronous no-input marker invocation returns the finalized Response | External concrete implementation and trait object | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T07 reviewed/realized; human component acceptance recorded below |
| NI-T08 | Asynchronous no-input marker invocation completes with the same Response contract | External concrete implementation and Send future | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T08 reviewed/realized; human component acceptance recorded below |
| NI-T09 | Existing Driver Error is preserved, including provenance, in both execution models | Pass-through consumer cases using real Error | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T09 reviewed/realized; human component acceptance recorded below |
| NI-T10 | Response owns one non-nil Value with immutable access and no public construction bypass | Public negative compiler checks and source review | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T10 reviewed/realized; human component acceptance recorded below |
| NI-T11 | Supported traits and exact redacted Debug have no identity leakage in any builder state | Trait checks, formatting assertions and prohibited trait checks | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T11 reviewed/realized; human component acceptance recorded below |
| NI-T12 | Construction has no generation, parsing, clock, entropy, persistence or sequence effects | Source review; no simulated measurement proves absence | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T12 reviewed/realized; human component acceptance recorded below |
| NI-T13 | Existing canonical ULID, Error, Gateway roles and future are reused without new dependencies | Public identity/build/dependency inspection | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T13 reviewed/realized; human component acceptance recorded below |
| NI-T14 | Legacy identity behavior and unrelated exported APIs are preserved | Legacy suites and exact scoped source comparison | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T14 reviewed/realized; human component acceptance recorded below |
| NI-T15 | Breaking migration is explicit; no duplicate modern seam or automatic adapter | Consumer documentation and compiler rejection of old binding | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T15 reviewed/realized; human component acceptance recorded below |
| NI-T16 | A copied accessor value cannot mutate finalized Response; shared use has no mutable API | Borrow/copy use, Send/Sync checks and source review | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T16 reviewed/realized; human component acceptance recorded below |
| NI-T17 | Documentation preserves pre-lock clock validation and synchronized candidate/finalize/commit, without claiming a Kernel Driver implementation | Document fidelity review only; actual Driver/concurrency/commit evidence is external | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T17 reviewed/realized; human component acceptance recorded below |
| NI-T18 | Availability, qualification and receipt limits are truthful; wrapper success is not issuance-history or delivery proof | Contract/documentation review; no product/release claim | [Source-review assessment](source-realization-review.md#target-implementation-review): NI-T18 reviewed/realized; human component acceptance recorded below |

## Required linked records

- Implementation checklist: [NI-GW](implementation-checklist.md).
- Implementation Review: [canonical actual assessment](source-realization-review.md); one review scope and target owner.
- Source-layout manifest: [authoritative manifest](source-layout-manifest.md).
- Blueprint Package Manifest: [03](../../03-blueprint-package.md).
- Planned-versus-actual blueprint-package comparison: [03 comparison](../../03-blueprint-package.md#planned-to-actual-package-comparison).
- Planned-versus-actual source-layout comparison: [manifest](source-layout-manifest.md#planned-to-actual-comparison).
- Layout deviations/dispositions: same manifest; NI-F17 exception approved at NI-D07.
- Source tests/target mappings: [component inventory](implementation-checklist.md#planned-test-inventory)
  and [06 exact procedures](../../06-source-implementation-readiness.md#implementation-plan).
- Orchestration composition/child review: not applicable to this Kernel component.
- Qualification: [09 method/results and acceptance](../../09-qualification.md); all three procedures passed and were accepted by the user.
- Decision/approval: [Work Package section 7](../../00-work-package.md#7-decisions-approvals-and-blockers).
- Validation outputs: [verification.json](verification.json), exact actual source/dependency hashes and command output; source tests separate from readiness/qualification.

## Acceptance decision

**Accepted; component disposition: realized.**

Accepting authority: user in Kernel OSS component-owner capacity.
Acceptance date: 2026-10-23.
Actual statement: the user's subsequent **“approved”** after the final bounded
NI-GW assessment concluded there were no actionable findings and recommended
component acceptance. This is the new component decision, not reused NI-D08
implementation authorization or agent approval.

Exact subject: kernel-new-identity-gw@0.1.0, all 34 NI-F01–NI-F34 file entries,
NI-DIR01–NI-DIR21 and NI-M01–NI-M11 actual layout, all 18 owned targets, and the
five blueprint-package files. Source state is HEAD
`8b019e0066aec82b14cf47487b84ccddf78ea9e3` plus the uncommitted files whose
SHA-256 identities are in [verification.json](verification.json). Every input
hash was rechecked unchanged immediately before recording this decision. The
exact source/layout review is [NI-GW-IR01](source-realization-review.md).

The prior acceptance assessment's NI-ACC-01/02 record corrections were applied
and rechecked; the subsequent fresh review found no actionable remaining issue.
No accepted source finding or residual implementation obligation remains.
Record-state updates here and at linked mirrors change no contract/source input.
Changed source or material contract scope requires applicability assessment and
affected renewed review/approval; this acceptance is not permission to widen it.

Exclusions: no production Driver/sequence/concurrency/cancellation qualification,
Application/facade/Identity adoption, release selection, publication, staging,
commit, push, tag or installation. Consumer qualification and closure are
separate outcomes, subsequently accepted/recorded at 09 and 10. No duplicate acceptance
ledger or historical snapshot is created.

### Orchestration acceptance, when applicable

Not applicable: this component adds no Orchestration Usecase, child invocation,
Application construction, Handler or Event delivery. The example is a local
consumer qualification vehicle, not a production orchestration component.

Acceptance status: `accepted`. Final component disposition: `realized`.
Source-layout manifest status: `accepted` (read-only mirror).
Source-layout manifest disposition: `active` (read-only mirror).
No realized acceptance is possible with unresolved Layout IDs, required targets,
actionable findings or missing evidence/approval. A later partial determination
must identify its exact bounded scope and permitted residual treatment.

Reviewer: Codex prepared and verified the evidence; user supplied actual acceptance.
Acceptance date: 2026-10-23.
Approval reference: Acceptance decision above; user’s “approved” to the corrected bounded result.
