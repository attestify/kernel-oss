# NI-GW source-layout manifest

This is the only layout owner for NI-GW. It is finalized preparation after
NI-D06 blueprint approval and now approved by NI-D07, including the named
example exception. Its exact approved input hash is retained in Work Package
section 7; actual comparison below records the NI-D08-authorized candidate.
This manifest grants no implementation permission or component acceptance.
Paths below are both repository-relative and source-project-relative; source
project and repository root are the same Cargo crate.

## Manifest identity

```text
component_id: NI-GW
source_project: kernel-oss (root Cargo project)
repository_source_root: .
source_project_relative_root: .
language: Rust (edition 2024)
language_specification: 7-specifications/rust/23-rust-module-organization.md
language_specification_version_or_sha: f0b884af3e3a68218c8dafaddd8a244eba6532bf
governing_blueprint_or_specification: kernel-new-identity-gw@0.1.0
blueprint_package_manifest: ../../03-blueprint-package.md
manifest_status: accepted
manifest_disposition: active
versioning_mode: single
realization_id: kernel-new-identity-rust
realization_role: none
active_version: unversioned
selected_realization: bounded support objects; no production Driver
deprecation_status: not-applicable
versioning_decision: existing module paths; no side-by-side source version
entrypoint_verification_boundary: public consumer and checked composition example
owner: Attestify Kernel OSS
reviewer: Codex (actual source inspection, 2026-10-23)
```

Root package coordinates follow the independently governed Kernel's existing
layout, not a new product 2-source/ tree. No source is relocated outside this
repository or into an Application/Domain project. The declaration leaf exception
is selected only for NI-F02: unversioned, declaration-only, no children or
executable behavior. Response and builder share their parent-owned object module,
with sibling tests. No production realization directory is fabricated.

The [Work Package](../../00-work-package.md#7-decisions-approvals-and-blockers)
owns NI-D07 exact layout approval and any changes. NI-D06 approved the blueprint; this manifest was finalized afterward for
its separate approval. NI-D07 selected the bounded example exception below. A separate Realization Specification
is not currently indicated: the approved Rust consumer contract and existing
language rules define all bounded behavior; no platform, native resource or
library-specific behavior is added. Reassess at Source Implementation Readiness;
if necessary, resolve its compliant owning home before readiness rather than
creating an empty or source-project-local specification.

## Field placement and joining rules

Owner above applies to every path. Source dependencies join by Layout ID below;
execution-task joins belong only to the generated task matrix. Row statuses and
dispositions use the manifest vocabulary. Annotation result is distinct and
now assessed against actual source below. Files are required; no speculative conditional file is
introduced. Task execution IDs/status belong to 07, not this manifest. Human component acceptance is not assigned here.

## Authority and lifecycle

Behavior: current consumer contract and NI-D06-approved blueprint. Source shape: committed
Rust23 and Source-Layout Guide. The actual source/path comparison is complete below. Human component acceptance
is separately recorded by its owner in acceptance-record.md.

## Component-family completeness decision

| Family | Present? | Governing artifact/reason | Component | Layout IDs | Tests/qualification | Decision reference |
| --- | --- | --- | --- | --- | --- | --- |
| Usecase seam | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Usecase request | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Usecase response | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Default Usecase implementation | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Alternate Usecase implementation | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Child Usecase seam | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Gateway seam | yes | kernel-new-identity-gw@0.1.0 | NI-GW | NI-F01/02/04 | Tests below; qualification method in 09 | NI-D03/06/07 approved; NI-D08 execution authorized |
| Gateway request | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Gateway response | yes | kernel-new-identity-gw@0.1.0 | NI-GW | NI-F03/05 | Tests below; qualification method in 09 | NI-D03/06/07 approved; NI-D08 execution authorized |
| Gateway Driver realization | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Gateway Protocol | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Usecase Event Handler | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Dedicated Event Value | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Independent Value Object | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Entity | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Strategy | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Kernel object | yes | kernel-new-identity-gw@0.1.0 | NI-GW | NI-F01–NI-F05; retained NI-F25–NI-F29 | Tests below; qualification method in 09 | NI-D03/06/07 approved; NI-D08 execution authorized |
| Application boundary | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Application composition | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Application registration | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| I/O executable entrypoint | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| I/O Driver | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| I/O Protocol | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| I/O Adapter | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Client Driver | no | No new owned boundary of this family; retained/external relationships are in the recursive walk | none | none | Not an implementation target | Scope sections 2/7 |
| Source tests | yes | kernel-new-identity-gw@0.1.0 | NI-GW | NI-F04/05/07–NI-F16 | Tests below; qualification method in 09 | NI-D03/06/07 approved; NI-D08 execution authorized |
| Qualification | yes | kernel-new-identity-gw@0.1.0 | NI-GW | NI-F17 and 09-qualification.md | Tests below; qualification method in 09 | NI-D03/06/07 approved; NI-D08 execution authorized |


## Directory manifest

| Layout ID | Directory path | Operation | Parent layout ID | Architectural role | Bounded responsibility | Expected children | Governing reference | Status | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-DIR01 | . | retain | none | Kernel/source/test/docs home | Existing root or bounded capability child | README.md, CHANGELOG.md, Cargo.toml, Cargo.lock, src/, tests/, examples/, docs/ (scoped inventory) | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR02 | src | retain | NI-DIR01 | Kernel/source/test/docs home | Existing root or bounded capability child | Scoped child directories individually enumerated below; unrelated children retained | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR03 | src/gateway | retain | NI-DIR02 | Kernel/source/test/docs home | Existing root or bounded capability child | mod.rs, new_identity/, identity/ (other existing children retained) | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR04 | src/gateway/new_identity | retain | NI-DIR03 | Kernel/source/test/docs home | Existing root or bounded capability child | mod.rs, seam.rs, tests.rs, response/, tests/ | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR05 | src/gateway/new_identity/response | create | NI-DIR04 | Kernel/source/test/docs home | Existing root or bounded capability child | mod.rs, tests.rs | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR06 | src/gateway/identity | retain | NI-DIR03 | Kernel/source/test/docs home | Existing root or bounded capability child | mod.rs, tests.rs | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR07 | tests | retain | NI-DIR01 | Kernel/source/test/docs home | Existing root or bounded capability child | new_identity_consumer.rs, new_identity_compile.rs | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR08 | tests/fixtures | retain | NI-DIR07 | Kernel/source/test/docs home | Existing root or bounded capability child | Scoped child directories individually enumerated below; unrelated children retained | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR09 | tests/fixtures/new_identity | create | NI-DIR08 | Kernel/source/test/docs home | Existing root or bounded capability child | positive.rs, response_literal.rs, response_default.rs, response_mutation.rs, raw_ulid_result.rs, response_copy.rs, response_hash.rs | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR10 | examples | retain | NI-DIR01 | Kernel/source/test/docs home | Existing root or bounded capability child | gateway_usecase_composition.rs | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR11 | docs | retain | NI-DIR01 | Kernel/source/test/docs home | Existing root or bounded capability child | README.md, kernel-catalog.md, testing.md | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR12 | docs/gateway | retain | NI-DIR11 | Kernel/source/test/docs home | Existing root or bounded capability child | Scoped child directories individually enumerated below; unrelated children retained | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR13 | docs/gateway/new_identity | retain | NI-DIR12 | Kernel/source/test/docs home | Existing root or bounded capability child | README.md, blueprint.md, blueprint.toml, diagrams/ | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR14 | src/gateway/new_identity/tests | create | NI-DIR04 | test-only support | Test-only fixture owner | value/ | Rust23 internal support rule; NI-D06 blueprint | accepted | active |
| NI-DIR15 | src/gateway/new_identity/tests/value | create | NI-DIR14 | test-only support | Declaration/re-export barrel | mod.rs, static_new_identity_gateway/, async_static_new_identity_gateway/ | Rust23 internal support rule; NI-D06 blueprint | accepted | active |
| NI-DIR16 | src/gateway/new_identity/tests/value/static_new_identity_gateway | create | NI-DIR15 | test-only support | Existing synchronous fixture type home | mod.rs, tests.rs | Rust23 internal support rule; NI-D06 blueprint | accepted | active |
| NI-DIR17 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway | create | NI-DIR15 | test-only support | Existing asynchronous fixture type home | mod.rs, tests.rs | Rust23 internal support rule; NI-D06 blueprint | accepted | active |
| NI-DIR18 | src/response | retain | NI-DIR02 | Retained bounded dependency/package home | Preserve current contents; no behavior change | mod.rs (scoped paths; other existing children retained) | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR19 | src/ulid | retain | NI-DIR02 | Retained bounded dependency/package home | Preserve current contents; no behavior change | mod.rs (scoped paths; other existing children retained) | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR20 | src/error | retain | NI-DIR02 | Retained bounded dependency/package home | Preserve current contents; no behavior change | mod.rs (scoped paths; other existing children retained) | kernel-new-identity-gw@0.1.0 | accepted | active |
| NI-DIR21 | docs/gateway/new_identity/diagrams | retain | NI-DIR13 | Retained bounded dependency/package home | Preserve current contents; no behavior change | sequence.puml, sequence.svg (scoped paths; other existing children retained) | kernel-new-identity-gw@0.1.0 | accepted | active |

## File manifest

| Layout ID | Repository-relative file path | Source-project-relative file path | Applicability | Applicability reason | Operation | Parent layout ID | File role | Required declarations or symbols | Expected behavior/content | Forbidden content | Public surface | Test companion IDs | Blueprint/specification target IDs | Status | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-F01 | src/gateway/new_identity/mod.rs | src/gateway/new_identity/mod.rs | required | Required by this bounded slice | modify | NI-DIR04 | barrel | mod seam; private response; pub re-exports | Declaration/re-export barrel only; publicly expose two markers and Response/builder | Executable construction or Driver logic | Two markers and two support types | NI-F04 | NI-T07–NI-T15 | accepted | active |
| NI-F02 | src/gateway/new_identity/seam.rs | src/gateway/new_identity/seam.rs | required | Required by this bounded slice | create | NI-DIR04 | seam | NewIdentityGW; AsyncNewIdentityGW | Unversioned declaration-only markers bound to owned Response; no child modules | Executables, validation, Driver or default implementation | Existing two marker paths retained | NI-F04 | NI-T07–NI-T09, NI-T13, NI-T15 | accepted | active |
| NI-F03 | src/gateway/new_identity/response/mod.rs | src/gateway/new_identity/response/mod.rs | required | Required by this bounded slice | create | NI-DIR05 | response | NewIdentityResponse; NewIdentityResponseBuilder | Approved methods, private state, delegating constructors, consuming setter/finalization, exact errors and manual redacted Debug | New Value/Entity, public fields/mutators, Response Default/Copy/Hash, generation or unchecked construction | Re-export both types through capability barrel | NI-F05 | NI-T01–NI-T06, NI-T10–NI-T13, NI-T16 | accepted | active |
| NI-F04 | src/gateway/new_identity/tests.rs | src/gateway/new_identity/tests.rs | required | Required by this bounded slice | modify | NI-DIR04 | test | Existing three marker behaviors and focused seam success/error tests | Use nonzero finalized Responses; retain the two synchronous test names and apply the exact asynchronous rename in 06; import NI-F30 through #[path="tests/value/mod.rs"]; remove the two inline fixture declarations after extraction; complete Error/provenance assertions | Copied replacement Response/ULID/Error; lost existing test behavior | None | none | NI-T07–NI-T09, NI-T13 | accepted | active |
| NI-F05 | src/gateway/new_identity/response/tests.rs | src/gateway/new_identity/response/tests.rs | required | Required by this bounded slice | create | NI-DIR05 | test | Focused Response/builder behavioral tests | Ordinary interface construction/traits/errors/boundary assertions and provenance absence | Private state access or helper tests replacing public behavior | None | none | NI-T01–NI-T06, NI-T10, NI-T11, NI-T16 | accepted | active |
| NI-F06 | src/gateway/identity/mod.rs | src/gateway/identity/mod.rs | required | Retained dependency | retain | NI-DIR06 | compatibility | Legacy IdentityGateway and clone support | Retain deprecated signatures and executable behavior | New adapter or change to legacy nil behavior | Existing deprecated surface | NI-F07 | NI-T14 | accepted | active |
| NI-F07 | src/gateway/identity/tests.rs | src/gateway/identity/tests.rs | required | Retained dependency | retain | NI-DIR06 | test | Existing legacy tests | Run unchanged as compatibility evidence | Weakened assertions | None | none | NI-T14 | accepted | active |
| NI-F08 | tests/new_identity_consumer.rs | tests/new_identity_consumer.rs | required | Required by this bounded slice | create | NI-DIR07 | test | Public consumer tests | External sync/async/trait-object usage, exact values and Error/provenance; import NI-F30 through #[path="../src/gateway/new_identity/tests/value/mod.rs"]; bind parent imports to public kernel_oss types; no copied fixtures | Local replacement Kernel contracts | None | none | NI-T07–NI-T09, NI-T11, NI-T13, NI-T16 | accepted | active |
| NI-F09 | tests/new_identity_compile.rs | tests/new_identity_compile.rs | required | Required by this bounded slice | create | NI-DIR07 | test | Bounded offline compiler harness | Real path dependency; positive control first; inspect expected negative diagnostics; temp files only under target | New compile framework/dependency, product Driver | None | none | NI-T10, NI-T11, NI-T15 | accepted | active |
| NI-F10 | tests/fixtures/new_identity/positive.rs | tests/fixtures/new_identity/positive.rs | required | Required by this bounded slice | create | NI-DIR09 | test | Positive public fixture main | Build/run real support API; exact success, missing/nil error, accessor and Debug assertions; no output | Copied Response or builder | None | none | NI-T01, NI-T02, NI-T03, NI-T11, NI-T13 | accepted | active |
| NI-F11 | tests/fixtures/new_identity/response_literal.rs | tests/fixtures/new_identity/response_literal.rs | required | Required by this bounded slice | create | NI-DIR09 | test | Private-field negative main | Try a Response literal; require privacy rejection | Unrelated compile failure | None | none | NI-T10 | accepted | active |
| NI-F12 | tests/fixtures/new_identity/response_default.rs | tests/fixtures/new_identity/response_default.rs | required | Required by this bounded slice | create | NI-DIR09 | test | Missing Default negative main | Attempt Response Default; require missing trait/method rejection | Stub default implementation | None | none | NI-T10, NI-T11 | accepted | active |
| NI-F13 | tests/fixtures/new_identity/response_mutation.rs | tests/fixtures/new_identity/response_mutation.rs | required | Required by this bounded slice | create | NI-DIR09 | test | Immutable-access negative main | Attempt mutation through identity(); require immutable-borrow rejection | Mutation of copied ULID mistaken for violation | None | none | NI-T10, NI-T16 | accepted | active |
| NI-F14 | tests/fixtures/new_identity/raw_ulid_result.rs | tests/fixtures/new_identity/raw_ulid_result.rs | required | Required by this bounded slice | create | NI-DIR09 | test | Old marker/result negative fixture | Require existing marker result as raw ULID; reject associated/result mismatch | Duplicate modern seam | None | none | NI-T15 | accepted | active |
| NI-F15 | tests/fixtures/new_identity/response_copy.rs | tests/fixtures/new_identity/response_copy.rs | required | Required by this bounded slice | create | NI-DIR09 | test | No Copy negative main | Require Copy for Response; intended trait rejection | Failure caused by irrelevant imports | None | none | NI-T11 | accepted | active |
| NI-F16 | tests/fixtures/new_identity/response_hash.rs | tests/fixtures/new_identity/response_hash.rs | required | Required by this bounded slice | create | NI-DIR09 | test | No Hash negative main | Require Hash for Response; intended trait rejection | Failure caused by irrelevant imports | None | none | NI-T11 | accepted | active |
| NI-F17 | examples/gateway_usecase_composition.rs | examples/gateway_usecase_composition.rs | required | Required by this bounded slice | modify | NI-DIR10 | example | Existing static Gateway and RegisterUser execution | Finalize owned Gateway Response then extract identity; retain deterministic user/email assertions | New product Driver or changed Domain example outcome | Existing checked example | none | NI-T07, NI-T15 | accepted | active |
| NI-F18 | docs/gateway/new_identity/README.md | docs/gateway/new_identity/README.md | required | Required by this bounded slice | modify | NI-DIR13 | documentation | Approved consumer contract and examples | Preserve behavior; update snippets and availability only against actual implementation/release state | Invented release/adoption or delivery backlinks | Current consumer guide | none | NI-T01–NI-T18 | accepted | active |
| NI-F19 | docs/README.md | docs/README.md | required | Required by this bounded slice | modify | NI-DIR11 | documentation | Consumer guide index | Keep actual contract availability and navigation accurate | API-exists claim before implementation | Documentation index | none | NI-T15, NI-T18 | accepted | active |
| NI-F20 | docs/kernel-catalog.md | docs/kernel-catalog.md | required | Required by this bounded slice | modify | NI-DIR11 | documentation | Gateway and Request/Response tables | At implementation adopt actual owned-response rows and constructor entries with explicit migration; distinguish release availability | Retagging 0.6.0 documentation as if its API changed | Catalog | none | NI-T13–NI-T15, NI-T18 | accepted | active |
| NI-F21 | docs/testing.md | docs/testing.md | required | Required by this bounded slice | modify | NI-DIR11 | documentation | New Identity test/harness paragraph | Exact suite paths, compiler obligations and discovery preservation | Lowered existing census | Test guidance | none | NI-T10, NI-T14, NI-T15 | accepted | active |
| NI-F22 | README.md | README.md | required | Required by this bounded slice | modify | NI-DIR01 | documentation | Shared seams and architecture navigation | Link capability guide; retain actual released installation coordinate until release authorization | Unpublished dependency presented as released | Root consumer README | none | NI-T15, NI-T18 | accepted | active |
| NI-F23 | CHANGELOG.md | CHANGELOG.md | required | Required by this bounded slice | modify | NI-DIR01 | documentation | Unreleased breaking transition entry | Document actual implementation and migration without selecting release/publication | Changing historical release claims | Root release history | none | NI-T14, NI-T15, NI-T18 | accepted | active |
| NI-F24 | Cargo.toml | Cargo.toml | required | Required by this bounded slice | modify | NI-DIR01 | configuration | Package include entries only | Include docs/**/*.toml and docs/**/*.svg for linked metadata/diagram; no dependency/version edits | New dependency or speculative release version | Package contents | none | NI-T13, NI-T18 | accepted | active |
| NI-F25 | Cargo.lock | Cargo.lock | required | Retained dependency | retain | NI-DIR01 | configuration | Existing locked resolution | Version remains 0.6.0 until separate release decision; dependencies unchanged | Unapproved lock refresh | Existing lock | none | NI-T13, NI-T14 | accepted | active |
| NI-F26 | src/gateway/mod.rs | src/gateway/mod.rs | required | Retained dependency | retain | NI-DIR03 | foundation | Shared Gateway roles | Unchanged shared traits and capability declaration | Reorganization of unrelated modules | Existing base identities | none | NI-T13, NI-T14 | accepted | active |
| NI-F27 | src/response/mod.rs | src/response/mod.rs | required | Retained dependency | retain | NI-DIR18 | foundation | ResponseFuture | Unchanged boxed Send result future | Universal Response trait | Existing future identity | none | NI-T13, NI-T14 | accepted | active |
| NI-F28 | src/ulid/mod.rs | src/ulid/mod.rs | required | Retained dependency | retain | NI-DIR19 | foundation | ULID | Retain nil, public numeric meaning and formatting | New identifier or global non-nil invariant | Existing ULID | none | NI-T13, NI-T14 | accepted | active |
| NI-F29 | src/error/mod.rs | src/error/mod.rs | required | Retained dependency | retain | NI-DIR20 | foundation | Error, Kind, Audience | Retain constructors/classification/provenance unchanged | New kind or provenance scheme | Existing Error | none | NI-T13, NI-T14 | accepted | active |
| NI-F30 | src/gateway/new_identity/tests/value/mod.rs | src/gateway/new_identity/tests/value/mod.rs | required | Reuse existing test fixtures in mandatory dedicated homes | create | NI-DIR15 | test-only barrel | StaticNewIdentityGateway; AsyncStaticNewIdentityGateway | Declare/re-export only; reused via explicit path by NI-F04 and NI-F08; no behavior | New production API or executable fixture behavior | pub(super) re-exports inside test owner; normal builds exclude this subtree | none | NI-T07–NI-T09, NI-T13 | accepted | active |
| NI-F31 | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | required | Reuse existing test fixtures in mandatory dedicated homes | create | NI-DIR16 | test-only implementation | StaticNewIdentityGateway::new; VoidGateway/NewIdentityGW impls | Reuse existing fixture name; privately store Result<NewIdentityResponse, Error>; infallible new accepts that typed outcome; execute clones it without mutation | Production Driver/state policy, custom Kernel types, private production-field access | pub(crate) fixture and constructor within test-only crates; no normal library export | NI-F32 | NI-T07, NI-T09, NI-T13 | accepted | active |
| NI-F32 | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | required | Reuse existing test fixtures in mandatory dedicated homes | create | NI-DIR16 | test | Focused synchronous fixture companion | Ordinary constructor and trait invocation; configured success and complete Error/provenance remain exact across repeated calls | Private outcome inspection or production test hook | none | none | NI-T07, NI-T09 | accepted | active |
| NI-F33 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | required | Reuse existing test fixtures in mandatory dedicated homes | create | NI-DIR17 | test-only implementation | AsyncStaticNewIdentityGateway::new; AsyncVoidGateway/AsyncNewIdentityGW impls | Reuse existing fixture name; privately store typed Result; infallible constructor; execute clones outcome into boxed Send future with no generation | Production Driver, hidden executor/worker, duplicate ULID/Error/Response | pub(crate) fixture and constructor within test-only crates; no normal library export | NI-F34 | NI-T08, NI-T09, NI-T13 | accepted | active |
| NI-F34 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | required | Reuse existing test fixtures in mandatory dedicated homes | create | NI-DIR17 | test | Focused asynchronous fixture companion | Ordinary constructor and completed trait future; configured success and Error/provenance preserved on repeated calls | Private outcome inspection; implying runtime scheduling or cancellation qualification | none | none | NI-T08, NI-T09 | accepted | active |

## Source annotation manifest

| Annotation ID | Source artifact or Layout ID | Repository-relative source path | Source-project-relative path | Source symbol or smallest governed artifact | Source role | Governing blueprint/specification and version | Target IDs | Required fields | Actual annotation location | Status | Result | Disposition | Finding or follow-up |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-ANN01 | NI-F01 | src/gateway/new_identity/mod.rs | src/gateway/new_identity/mod.rs | mod seam; private response; pub re-exports | software-seam | kernel-new-identity-gw@0.1.0 | NI-T07–NI-T15 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | src/gateway/new_identity/mod.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN02 | NI-F02 | src/gateway/new_identity/seam.rs | src/gateway/new_identity/seam.rs | NewIdentityGW; AsyncNewIdentityGW | software-seam | kernel-new-identity-gw@0.1.0 | NI-T07–NI-T09, NI-T13, NI-T15 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | src/gateway/new_identity/seam.rs:6; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN03 | NI-F03 | src/gateway/new_identity/response/mod.rs | src/gateway/new_identity/response/mod.rs | NewIdentityResponse; NewIdentityResponseBuilder | response | kernel-new-identity-gw@0.1.0 | NI-T01–NI-T06, NI-T10–NI-T13, NI-T16 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | src/gateway/new_identity/response/mod.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN04 | NI-F04 | src/gateway/new_identity/tests.rs | src/gateway/new_identity/tests.rs | Existing three marker tests and focused seam success/error tests | test | kernel-new-identity-gw@0.1.0 | NI-T07–NI-T09, NI-T13 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | src/gateway/new_identity/tests.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN05 | NI-F05 | src/gateway/new_identity/response/tests.rs | src/gateway/new_identity/response/tests.rs | Focused Response/builder behavioral tests | test | kernel-new-identity-gw@0.1.0 | NI-T01–NI-T06, NI-T10, NI-T11, NI-T16 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | src/gateway/new_identity/response/tests.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN08 | NI-F08 | tests/new_identity_consumer.rs | tests/new_identity_consumer.rs | Public consumer tests | test | kernel-new-identity-gw@0.1.0 | NI-T07–NI-T09, NI-T11, NI-T13, NI-T16 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/new_identity_consumer.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN09 | NI-F09 | tests/new_identity_compile.rs | tests/new_identity_compile.rs | Bounded offline compiler harness | test | kernel-new-identity-gw@0.1.0 | NI-T10, NI-T11, NI-T15 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/new_identity_compile.rs:2; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN10 | NI-F10 | tests/fixtures/new_identity/positive.rs | tests/fixtures/new_identity/positive.rs | Positive public fixture main | test | kernel-new-identity-gw@0.1.0 | NI-T01, NI-T02, NI-T03, NI-T11, NI-T13 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/fixtures/new_identity/positive.rs:1; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN11 | NI-F11 | tests/fixtures/new_identity/response_literal.rs | tests/fixtures/new_identity/response_literal.rs | Private-field negative main | test | kernel-new-identity-gw@0.1.0 | NI-T10 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/fixtures/new_identity/response_literal.rs:1; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN12 | NI-F12 | tests/fixtures/new_identity/response_default.rs | tests/fixtures/new_identity/response_default.rs | Missing Default negative main | test | kernel-new-identity-gw@0.1.0 | NI-T10, NI-T11 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/fixtures/new_identity/response_default.rs:1; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN13 | NI-F13 | tests/fixtures/new_identity/response_mutation.rs | tests/fixtures/new_identity/response_mutation.rs | Immutable-access negative main | test | kernel-new-identity-gw@0.1.0 | NI-T10, NI-T16 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/fixtures/new_identity/response_mutation.rs:1; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN14 | NI-F14 | tests/fixtures/new_identity/raw_ulid_result.rs | tests/fixtures/new_identity/raw_ulid_result.rs | Old marker/result negative fixture | test | kernel-new-identity-gw@0.1.0 | NI-T15 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/fixtures/new_identity/raw_ulid_result.rs:1; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN15 | NI-F15 | tests/fixtures/new_identity/response_copy.rs | tests/fixtures/new_identity/response_copy.rs | No Copy negative main | test | kernel-new-identity-gw@0.1.0 | NI-T11 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/fixtures/new_identity/response_copy.rs:1; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN16 | NI-F16 | tests/fixtures/new_identity/response_hash.rs | tests/fixtures/new_identity/response_hash.rs | No Hash negative main | test | kernel-new-identity-gw@0.1.0 | NI-T11 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | tests/fixtures/new_identity/response_hash.rs:1; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN17 | NI-F17 | examples/gateway_usecase_composition.rs | examples/gateway_usecase_composition.rs | StaticNewIdentityGateway implementation of VoidGateway / NewIdentityGW | implementation | kernel-new-identity-gw@0.1.0 | NI-T07, NI-T15 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size when applicable | examples/gateway_usecase_composition.rs:414; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN31 | NI-F31 | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | StaticNewIdentityGateway::new; VoidGateway/NewIdentityGW impls | implementation | kernel-new-identity-gw@0.1.0 | NI-T07, NI-T09, NI-T13 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size for tests | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN32 | NI-F32 | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | Focused synchronous fixture companion | test | kernel-new-identity-gw@0.1.0 | NI-T07, NI-T09 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size for tests | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN33 | NI-F33 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | AsyncStaticNewIdentityGateway::new; AsyncVoidGateway/AsyncNewIdentityGW impls | implementation | kernel-new-identity-gw@0.1.0 | NI-T08, NI-T09, NI-T13 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size for tests | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |
| NI-ANN34 | NI-F34 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | Focused asynchronous fixture companion | test | kernel-new-identity-gw@0.1.0 | NI-T08, NI-T09 | Blueprint; Blueprint type: gateway; Role; Verification targets; Layout; Test size for tests | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs:3; module/item docs and each test function where applicable | accepted | reviewed | active | Detailed actual source/test assessment in source-realization-review.md; no unresolved finding |


Required source annotation fields are `Blueprint` with exact identity/version,
`Blueprint type: gateway` and a controlled `Role`. Use `Verification targets` for
applicable direct behavioral claims, `Test size` for classified tests and the local
`Layout` ID as additional information. Fields belong on the smallest governed
artifact; the table above plans those annotations rather than replacing them.

`software-seam` describes the capability declarations/re-exports; `response`
includes its parent-owned builder; `test` describes source verification. In the
composition example, `implementation` applies to the concrete Gateway implementation,
not every declaration in the example file. File-role descriptions such as barrel,
seam, fixture and example remain layout classifications, not new annotation roles.
NI-F30 is a declaration-only private test-fixture barrel with no independently
governed public surface or direct behavioral claim; it needs no invented source
role/target annotation. Its children and their companions carry exact annotations.
Every authored test uses the `test` role and applicable size: SM for focused or
in-process consumer checks, MD for the compiler subprocess boundary. These are
contract/Layout IDs, never task IDs or delivery links. Existing unrelated source
is not mass-annotated.

NI-T12 requires review of the actual production construction source (NI-F03).
Ordinary-interface unit tests NI-F05 do not claim that invariant. The positive
fixture NI-F10 directly checks NI-T01/02 errors as well as its success, diagnostic
and type-identity targets. The grouped compiler-test inventory lists the union of
its fixture obligations; each actual source annotation must identify only the
responsibility that source directly verifies.

## Generated and external artifact manifest

No generated production source or external package is added. The root declaration,
ULID, Error and future are retained dependencies, not external copies. The rendered
SVG and metadata are individually owned by the package manifest, with packaging
changes covered by NI-F24; do not duplicate their generation authority here.
Temporary compiler manifests/locks/output are generated under target/ only, not
committed or authoritative artifacts. No new runtime/dev dependencies.

## Test-companion manifest

| Layout ID | Test path | Test role | Covered module/file IDs | Target IDs | Expected test behaviors | Test size | Fixture requirements | Exception reason |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-F04 | src/gateway/new_identity/tests.rs | ordinary interface | NI-F02 | NI-T07–NI-T09, NI-T13 | Use nonzero finalized Responses; retain the two synchronous test names and apply the exact asynchronous rename in 06; import NI-F30 through #[path="tests/value/mod.rs"]; remove the two inline fixture declarations after extraction; complete Error/provenance assertions | SM | Real library and exact diagnostic controls | none — ordinary source test with the recorded covered boundary |
| NI-F05 | src/gateway/new_identity/response/tests.rs | ordinary interface | NI-F03 | NI-T01–NI-T06, NI-T10, NI-T11, NI-T16 | Ordinary interface construction/traits/errors/boundary assertions and provenance absence | SM | Real library and exact diagnostic controls | none — ordinary source test with the recorded covered boundary |
| NI-F07 | src/gateway/identity/tests.rs | ordinary interface | NI-F06 | NI-T14 | Run unchanged as compatibility evidence | SM | Real library and exact diagnostic controls | none — ordinary source test with the recorded covered boundary |
| NI-F08 | tests/new_identity_consumer.rs | ordinary interface | NI-F01–NI-F03 | NI-T07–NI-T09, NI-T11, NI-T13, NI-T16 | External sync/async/trait-object usage, exact values and Error/provenance; import NI-F30 through #[path="../src/gateway/new_identity/tests/value/mod.rs"]; bind parent imports to public kernel_oss types; no copied fixtures | SM | Real library and exact diagnostic controls | none — ordinary source test with the recorded covered boundary |
| NI-F09 | tests/new_identity_compile.rs | compiler | NI-F01–NI-F03 | NI-T10, NI-T11, NI-T15 | Real path dependency; positive control first; inspect expected negative diagnostics; temp files only under target | MD | Real library and exact diagnostic controls | none — ordinary source test with the recorded covered boundary |
| NI-F10 | tests/fixtures/new_identity/positive.rs | fixture | NI-F01–NI-F03 | NI-T01, NI-T02, NI-T03, NI-T11, NI-T13 | Build/run real support API; exact success, missing/nil error, accessor and Debug assertions; no output | SM | Real library and exact diagnostic controls | Standalone compiler fixture root; execution/rejection is verified by NI-F09, not a sibling unit-test file |
| NI-F11 | tests/fixtures/new_identity/response_literal.rs | fixture | NI-F01–NI-F03 | NI-T10 | Try a Response literal; require privacy rejection | SM | Real library and exact diagnostic controls | Standalone compiler fixture root; execution/rejection is verified by NI-F09, not a sibling unit-test file |
| NI-F12 | tests/fixtures/new_identity/response_default.rs | fixture | NI-F01–NI-F03 | NI-T10, NI-T11 | Attempt Response Default; require missing trait/method rejection | SM | Real library and exact diagnostic controls | Standalone compiler fixture root; execution/rejection is verified by NI-F09, not a sibling unit-test file |
| NI-F13 | tests/fixtures/new_identity/response_mutation.rs | fixture | NI-F01–NI-F03 | NI-T10, NI-T16 | Attempt mutation through identity(); require immutable-borrow rejection | SM | Real library and exact diagnostic controls | Standalone compiler fixture root; execution/rejection is verified by NI-F09, not a sibling unit-test file |
| NI-F14 | tests/fixtures/new_identity/raw_ulid_result.rs | fixture | NI-F01–NI-F03 | NI-T15 | Require existing marker result as raw ULID; reject associated/result mismatch | SM | Real library and exact diagnostic controls | Standalone compiler fixture root; execution/rejection is verified by NI-F09, not a sibling unit-test file |
| NI-F15 | tests/fixtures/new_identity/response_copy.rs | fixture | NI-F01–NI-F03 | NI-T11 | Require Copy for Response; intended trait rejection | SM | Real library and exact diagnostic controls | Standalone compiler fixture root; execution/rejection is verified by NI-F09, not a sibling unit-test file |
| NI-F16 | tests/fixtures/new_identity/response_hash.rs | fixture | NI-F01–NI-F03 | NI-T11 | Require Hash for Response; intended trait rejection | SM | Real library and exact diagnostic controls | Standalone compiler fixture root; execution/rejection is verified by NI-F09, not a sibling unit-test file |
| NI-F32 | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | fixture verification | NI-F31 | NI-T07, NI-T09 | Ordinary constructor and trait invocation; configured success and complete Error/provenance remain exact across repeated calls | SM | Real Kernel types and ordinary fixture construction | none — required executable child companion |
| NI-F34 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | fixture verification | NI-F33 | NI-T08, NI-T09 | Ordinary constructor and completed trait future; configured success and Error/provenance preserved on repeated calls | SM | Real Kernel types and ordinary fixture construction | none — required executable child companion |


## Module relationship manifest

| Layout ID | Parent module ID | Child module/file ID | Relationship | Public or private | Parent declaration required | Re-export required | Reason |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NI-M01 | NI-F26 | NI-F01 | Existing public capability module | public | pub mod new_identity; | none | Retain existing public capability path |
| NI-M02 | NI-F01 | NI-F02 | Declaration leaf | private | mod seam; | pub use seam::{NewIdentityGW, AsyncNewIdentityGW}; | Existing names retained |
| NI-M03 | NI-F01 | NI-F03 | Owned support object | private | mod response; | pub use response::{NewIdentityResponse, NewIdentityResponseBuilder}; | No public implementation submodule |
| NI-M04 | NI-F01 | NI-F04 | Seam unit test companion | private | #[cfg(test)] mod tests; | none | Retain unit harness |
| NI-M05 | NI-F03 | NI-F05 | Response unit test companion | private | #[cfg(test)] mod tests; | none | Executable object test companion |
| NI-M06 | NI-F04 | NI-F30 | Unit-test fixture declarations | private | #[path="tests/value/mod.rs"] mod value; | use value::{StaticNewIdentityGateway, AsyncStaticNewIdentityGateway}; | Remove old inline fixture definitions; preserve all three existing behaviors with the exact asynchronous rename in 06 |
| NI-M07 | NI-F08 | NI-F30 | External consumer reuses actual fixture source | private | #[path="../src/gateway/new_identity/tests/value/mod.rs"] mod value; | use value::{StaticNewIdentityGateway, AsyncStaticNewIdentityGateway}; | No duplicate fake Kernel seam or copied fixture types |
| NI-M08 | NI-F30 | NI-F31 | Synchronous fixture home | private module; restricted fixture | mod static_new_identity_gateway; | pub(super) use static_new_identity_gateway::StaticNewIdentityGateway; | Only test-owner exposure |
| NI-M09 | NI-F30 | NI-F33 | Asynchronous fixture home | private module; restricted fixture | mod async_static_new_identity_gateway; | pub(super) use async_static_new_identity_gateway::AsyncStaticNewIdentityGateway; | Only test-owner exposure |
| NI-M10 | NI-F31 | NI-F32 | Executable fixture companion | private | #[cfg(test)] mod tests; | none | Required ordinary-interface verification |
| NI-M11 | NI-F33 | NI-F34 | Executable fixture companion | private | #[cfg(test)] mod tests; | none | Required ordinary-interface verification |


## Dependency and execution order

| Order | Layout ID | Depends on | Operation | Readiness condition | Acceptance evidence |
| --- | --- | --- | --- | --- | --- |
| 1 | NI-F06, NI-F07, NI-F25, NI-F26, NI-F27, NI-F28, NI-F29 | none | retain | Existing source/dependency identities checked; no implementation change | Existing suites and source comparison; later full preservation checks |
| 2 | NI-F01, NI-F02, NI-F03, NI-F04, NI-F05, NI-F30, NI-F31, NI-F32, NI-F33, NI-F34 | Retained NI-F25–NI-F29 | modify/create | NI-D07 and separate implementation authority effective; complete declarations, exports, support and companions together before core verification | Individually recorded contents/annotations/module joins and actual Response, marker and fixture-companion cases; reject missing or zero-test discovery |
| 3 | NI-F08, NI-F09, NI-F10, NI-F11, NI-F12, NI-F13, NI-F14, NI-F15, NI-F16 | Completed core batch in order 2 | create | Real public exports and shared fixture subtree are connected; external parent supplies its own public Kernel imports | Separate public sync/async success/error cases and compiler controls; each Layout ID keeps its own evidence |
| 4 | NI-F17, NI-F18, NI-F19, NI-F20, NI-F21, NI-F22, NI-F23, NI-F24 | Orders 2 and 3 | modify | Actual source behavior/public controls available; named example exception approved | Example, documentation, links and package checks, with separate results per Layout ID |


This is source dependency order, not a generated executable task matrix. Existing
foundations are retained prerequisites, not implementation tasks. Order 2 is one
coherent source/verification batch: NI-M02–NI-M06 and NI-M08–NI-M11 must be wired
before its tests can establish acceptance evidence. Do not accept NI-F05 before
its owning module/public paths exist, or NI-F04 before its fixture imports resolve.
Each included Layout ID still has individual evidence in the acceptance record;
grouping never merges those outcomes.

NI-M07 records the later external consumer's import context. NI-F08 is not a
predecessor of creating the shared fixture subtree: order 2 connects it under
NI-F04 first; order 3 reuses the same source under NI-F08 with public imports.
This removes the apparent dependency cycle without duplicating fixtures.

## Planned-to-actual comparison

2026-10-23 actual inspection of HEAD `8b019e0066aec82b14cf47487b84ccddf78ea9e3`
plus the uncommitted candidate. [Verification inputs/output](verification.json)
records all 34 file hashes, the seven retained hashes and exact commands. There
are 27 approved changed paths, no unplanned source/doc/configuration operation,
and no deletion. Blueprint package comparison remains owned by 03. This table
owns path comparison; findings and target conclusions belong to the linked review.

| Layout ID | Planned path | Actual path | Operation completed | Required contents present | Forbidden contents absent | Test companion present | Public surface correct | Result | Finding/disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-F01 | src/gateway/new_identity/mod.rs | src/gateway/new_identity/mod.rs | modify | yes; exact responsibilities inspected | yes within approved scope | yes: NI-F04 | yes; actual exposure matches | accepted | none |
| NI-F02 | src/gateway/new_identity/seam.rs | src/gateway/new_identity/seam.rs | create | yes; exact responsibilities inspected | yes within approved scope | yes: NI-F04 | yes; actual exposure matches | accepted | none |
| NI-F03 | src/gateway/new_identity/response/mod.rs | src/gateway/new_identity/response/mod.rs | create | yes; exact responsibilities inspected | yes within approved scope | yes: NI-F05 | yes; actual exposure matches | accepted | none |
| NI-F04 | src/gateway/new_identity/tests.rs | src/gateway/new_identity/tests.rs | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F05 | src/gateway/new_identity/response/tests.rs | src/gateway/new_identity/response/tests.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F06 | src/gateway/identity/mod.rs | src/gateway/identity/mod.rs | retain | yes; exact responsibilities inspected | yes within approved scope | yes: NI-F07 | yes; actual exposure matches | accepted | none |
| NI-F07 | src/gateway/identity/tests.rs | src/gateway/identity/tests.rs | retain | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F08 | tests/new_identity_consumer.rs | tests/new_identity_consumer.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F09 | tests/new_identity_compile.rs | tests/new_identity_compile.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F10 | tests/fixtures/new_identity/positive.rs | tests/fixtures/new_identity/positive.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F11 | tests/fixtures/new_identity/response_literal.rs | tests/fixtures/new_identity/response_literal.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F12 | tests/fixtures/new_identity/response_default.rs | tests/fixtures/new_identity/response_default.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F13 | tests/fixtures/new_identity/response_mutation.rs | tests/fixtures/new_identity/response_mutation.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F14 | tests/fixtures/new_identity/raw_ulid_result.rs | tests/fixtures/new_identity/raw_ulid_result.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F15 | tests/fixtures/new_identity/response_copy.rs | tests/fixtures/new_identity/response_copy.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F16 | tests/fixtures/new_identity/response_hash.rs | tests/fixtures/new_identity/response_hash.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F17 | examples/gateway_usecase_composition.rs | examples/gateway_usecase_composition.rs | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | NI-D07 named teaching-example exception |
| NI-F18 | docs/gateway/new_identity/README.md | docs/gateway/new_identity/README.md | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F19 | docs/README.md | docs/README.md | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F20 | docs/kernel-catalog.md | docs/kernel-catalog.md | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F21 | docs/testing.md | docs/testing.md | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F22 | README.md | README.md | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F23 | CHANGELOG.md | CHANGELOG.md | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F24 | Cargo.toml | Cargo.toml | modify | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F25 | Cargo.lock | Cargo.lock | retain | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F26 | src/gateway/mod.rs | src/gateway/mod.rs | retain | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F27 | src/response/mod.rs | src/response/mod.rs | retain | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F28 | src/ulid/mod.rs | src/ulid/mod.rs | retain | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F29 | src/error/mod.rs | src/error/mod.rs | retain | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F30 | src/gateway/new_identity/tests/value/mod.rs | src/gateway/new_identity/tests/value/mod.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F31 | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | src/gateway/new_identity/tests/value/static_new_identity_gateway/mod.rs | create | yes; exact responsibilities inspected | yes within approved scope | yes: NI-F32 | yes; actual exposure matches | accepted | none |
| NI-F32 | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | src/gateway/new_identity/tests/value/static_new_identity_gateway/tests.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |
| NI-F33 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/mod.rs | create | yes; exact responsibilities inspected | yes within approved scope | yes: NI-F34 | yes; actual exposure matches | accepted | none |
| NI-F34 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | src/gateway/new_identity/tests/value/async_static_new_identity_gateway/tests.rs | create | yes; exact responsibilities inspected | yes within approved scope | not required for declaration/test/doc/configuration or retained role | yes; actual exposure matches | accepted | none |

### Actual directory comparison

| Directory ID | Planned/actual path | Result |
| --- | --- | --- |
| NI-DIR01 | . | present in exact planned home |
| NI-DIR02 | src | present in exact planned home |
| NI-DIR03 | src/gateway | present in exact planned home |
| NI-DIR04 | src/gateway/new_identity | present in exact planned home |
| NI-DIR05 | src/gateway/new_identity/response | present in exact planned home |
| NI-DIR06 | src/gateway/identity | present in exact planned home |
| NI-DIR07 | tests | present in exact planned home |
| NI-DIR08 | tests/fixtures | present in exact planned home |
| NI-DIR09 | tests/fixtures/new_identity | present in exact planned home |
| NI-DIR10 | examples | present in exact planned home |
| NI-DIR11 | docs | present in exact planned home |
| NI-DIR12 | docs/gateway | present in exact planned home |
| NI-DIR13 | docs/gateway/new_identity | present in exact planned home |
| NI-DIR14 | src/gateway/new_identity/tests | present in exact planned home |
| NI-DIR15 | src/gateway/new_identity/tests/value | present in exact planned home |
| NI-DIR16 | src/gateway/new_identity/tests/value/static_new_identity_gateway | present in exact planned home |
| NI-DIR17 | src/gateway/new_identity/tests/value/async_static_new_identity_gateway | present in exact planned home |
| NI-DIR18 | src/response | present in exact planned home |
| NI-DIR19 | src/ulid | present in exact planned home |
| NI-DIR20 | src/error | present in exact planned home |
| NI-DIR21 | docs/gateway/new_identity/diagrams | present in exact planned home |

### Actual module relationships

| Relationship ID | Parent/child Layout IDs | Observed wiring/result |
| --- | --- | --- |
| NI-M01 | NI-F26 / NI-F01 | Retained public new_identity declaration; matches |
| NI-M02 | NI-F01 / NI-F02 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M03 | NI-F01 / NI-F03 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M04 | NI-F01 / NI-F04 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M05 | NI-F03 / NI-F05 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M06 | NI-F04 / NI-F30 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M07 | NI-F08 / NI-F30 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M08 | NI-F30 / NI-F31 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M09 | NI-F30 / NI-F33 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M10 | NI-F31 / NI-F32 | Exact planned module/path/re-export wiring inspected; matches |
| NI-M11 | NI-F33 / NI-F34 | Exact planned module/path/re-export wiring inspected; matches |

## Objective inspection evidence

```text
Source-tree inspection: git ls-files --cached --others --exclude-standard;
  pathlib existence/content/hash inspection of each Layout ID; direct Rust reads
Comparison method: each operation/parent/home/public surface against approved plan
Missing paths: none
Unexpected changed source/doc/configuration paths: none
Misplaced or combined responsibilities: none beyond approved NI-F17 teaching shape
Approved deviations: NI-F17 named teaching-example exception, NI-D07
Tests: all 23 planned library cases and nine external cases discovered and passed
Compiler controls: positive silent binary, six individually asserted negatives;
  raw-ULID negative checks both old caller and implementation binding
Reviewer: Codex, actual source inspection, 2026-10-23
```

## Layout acceptance

- [x] Every component-family decision is complete.
- [x] Every planned directory has a stable Layout ID and disposition.
- [x] Every planned file has a stable Layout ID and disposition.
- [x] Required declarations, behavior, public surfaces, and forbidden content
      are recorded for each applicable file.
- [x] Every executable module has a test companion or justified exception.
- [x] Every parent-child module relationship is recorded.
- [x] Every included Layout ID is referenced from an ordered task in the Work Package,
      or has an approved exclusion. Record-to-record references are permitted;
      source dependency joins remain Layout-based.
- [x] Every applicable blueprint/specification target is linked to a layout
      entry or an explicit review-only disposition.
- [x] The actual source tree has been objectively inspected.
- [x] All deviations have an owner, rationale, status, and disposition.

Layout result:

- [ ] `ready`
- [x] `realized`
- [ ] `partial`
- [ ] `blocked`

Manifest status `accepted`, disposition `active`: all 34 files, 21 directories,
11 module joins and 19 annotation rows match the NI-D07-approved shape. Each
changed path joins its ordered task; the seven explicitly retained dependencies
join the NI-TASK04 preservation review instead of invented edit tasks. The sole
NI-F17 structural exception is approved by NI-D07. [Implementation Review](source-realization-review.md)
owns source/target conclusions. The user’s bounded component acceptance includes these exact layout entries;
[the human decision](acceptance-record.md#acceptance-decision) is recorded separately.
Path-level acceptance is recorded here without duplicating that decision. No source-layout
deviation or required unresolved source finding remains.

## Final source selections and bounded exception

NI-F03 uses exactly private `identity: ULID` in Response and private
`identity: Option<ULID>` in Builder. Derive Clone/PartialEq/Eq on Response;
derive Clone/Default on Builder; implement Debug manually on both. Preserve the
consumer contract’s delegation chain: Response::builder to Builder::new to
Default. The consuming identity setter only replaces pending input. Finalization
uses private field validation, presence before nil, and the two exact system
processing errors. Use the existing ULID numeric accessor for the nil check,
never stringify/reparse. No extra method/trait/conversion is added.

Test fixture reuse: NI-F31/33 retain the two existing fixture type names, moving
their definitions out of NI-F04 into their mandatory homes. Each test-only type
has one typed `Result<NewIdentityResponse, Error>` and infallible `new(outcome)`;
execute clones the configured outcome. The asynchronous fixture returns an owned
boxed Send future. Shared support modules explicitly import existing Kernel
types from their owning test parent (`super::super`); NI-F04 imports them through
crate paths and NI-F08 through public kernel_oss paths. Restricted `pub(crate)`
fixture types/methods remain behind private test-only modules. There is no normal
library export, runtime Driver state allowance or private production-state access.
Required companion tests run in both test crates using the same source; that is
one shared fixture definition, not duplicated maintenance or a new component.

NI-F17 bounded structural exception, explicitly approved at NI-D07:
retain the existing eight struct declarations and the RegisterUserUC trait in the standalone teaching example
(EmailAddress, RegisteredUser, RegisterUserRequest and its Builder, RegisterUser
and its Builder, StaticNewIdentityGateway and its Builder). The existing
RegisterUserUC seam also remains in that teaching file; it is not a production
Usecase introduced by this delivery. The purpose is a
single runnable, readable composition lesson with its current Cargo example
coordinate and exact existing assertions, not a production Domain/Driver layout.
Only the Gateway Response binding/finalization/extraction and governed annotations
change. Splitting the entire pre-existing teaching application into production
module recipes would broaden this Kernel seam migration and obscure that lesson.
This is a named example-only exception under Rust23’s structural decision rule,
not an exemption based on small size/privacy and not permission to retain new
production/test-support types inline. NI-F04’s two fixtures instead use mandatory
homes. Evidence: compile/run NI-F17; retain exact identity and canonical email
assertions; compare all other example behavior and validate source traceability.
No production contract or User Usecase conformity is inferred from this example.

## Final path identity

This finalized candidate has 34 file Layout IDs (NI-F01–NI-F29, NI-F30–NI-F34),
21 directory IDs and 11 module-relationship IDs. The original provisional
29/13/5 counts describe earlier discovery only. NI-D07 approval identifies the
exact approved input hash and exception above. Seven tasks are generated in 07;
source implementation is now authorized under NI-D08; actual results follow.
