# New Identity Source Implementation Readiness

Authoritative gate assessment and bounded implementation plan for NI-GW.
Delivery path: `0-plan/1-task/new-identity-owned-response`;
[Work Package](00-work-package.md) section 7 owns authorizations. The approved
blueprint is `kernel-new-identity-gw@0.1.0`. Its five exact current hashes and
approval are recorded in [03](03-blueprint-package.md) and NI-D06. The [single
source-layout manifest](components/NI-GW/source-layout-manifest.md) owns exact
paths and joins. This document does not create a parallel Work Package or tasks.

Reviewer: Codex. Date: 2026-10-23. This is preparation/document assessment,
not independent human approval, Implementation Review or future source-test evidence.
NI-D06 and NI-D07 approvals are effective. Seven tasks were generated
after those gates; NI-D08 now authorizes implementation/source verification of
NI-TASK01–04. Those implementation/source-review tasks are now complete. No dependency migration, version
selection, publication or component acceptance is authorized by that decision.

Governing committed baseline: f0b884af3e3a68218c8dafaddd8a244eba6532bf (0.0.10).
Work Package section 10 records exact pinned files/sections and the separately
hashed 27 unselected working variants. Standards HEAD is unchanged; no working
variant is applied by this readiness assessment. Local Kernel source/contracts
and explicit user scope remain the product authority.

The complete committed readiness form is retained below. Checked conditional
items are assessed using the explicit applicability table, not silently waived.
The approval-before-task-generation item is now checked: NI-D07 was approved
before 07 was generated. Readiness remains ready; the separate Work Package
decision supplies actual approval. No source execution permission follows.

## Applicable specialized guides

Use the specialized guides that match the component families in this
delivery. These links supplement the general Source-Layout Guide; they do not
replace it. If a family is not in scope, its guide does not need to be used.

- [Usecase Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/usecase-blueprint-guide.md)
- [Gateway Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/gateway-blueprint-guide.md)
- [Gateway Driver Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/gateway-driver-blueprint-guide.md)
- [Gateway Protocol Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/gateway-protocol-blueprint-guide.md)
- [Event Handler Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/event-handler-blueprint-guide.md)
- [Value Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/value-blueprint-guide.md)
- [Application Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/application-blueprint-guide.md)
- [I/O Driver Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/io-driver-blueprint-guide.md)
- [I/O Protocol Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/io-protocol-blueprint-guide.md)
- [Client Driver Blueprint Guide](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/blueprint/guides/client-driver-blueprint-guide.md)

When a component family is in scope, use its corresponding specialized guide.
When a family is out of scope, do not use that guide and record the
non-applicability decision where the Work Package or component record
requires it.

CLI Drivers and Server Drivers are I/O Driver realizations. When they are in
scope, use the I/O Driver Blueprint Guide together with the applicable
CLI- or Server-specific guidance identified by the blueprint package or
governing Realization Specification. They do not require separate links
here unless they become independently governed readiness families.

No separate I/O Adapter guide is implied by this checklist. When I/O Adapter
work is in scope, select the applicable I/O Driver, I/O Protocol, source-
layout, language, and implementation-specific guidance according to the
approved standards.

## Governing package

- [x] The authoritative Work Package and `delivery_path` are linked.
- [x] The approved blueprint package is identified by exact ID and version.
- [x] The Blueprint Package Manifest is approved and its actual package files
      match the planned `blueprint.md`, `blueprint.toml`, diagram, and
      specialized-artifact entries.
- [x] The applicable requirements and language specifications are identified by exact version or pinned standards commit.
- [x] Every independently governed implementation or review boundary has a linked component implementation checklist.
- [x] Each component record identifies its Implementation Review and acceptance-record links.
- [x] The source project and source realization role are identified.
- [x] Every applicable component Realization Specification is identified
      by exact version and follows the
      [shared documentation-home rule](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/29-component-delivery-and-task-decomposition.md#realization-specification-documentation-homes)
      in its owning blueprint package. Any scoped home has explicit scope
      and selection; unresolved ownership, conflicting working copies or
      a source-project home block the affected implementation readiness.
- [x] Implementation-specific and qualification responsibilities are separate.
- [x] For Gateway Drivers, the [dependency-responsibility review](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/04-gateway-drivers.md#dependency-responsibility-review)
      covers the selected contract and planned realization, including when no
      separate Realization Specification is required. Reference still-applicable
      blueprint review and record the necessary additional API/environment evidence,
      verification feasibility and unresolved findings here. Required unknowns
      leave the affected verdict inconclusive and block readiness approval;
      completed future source tests are not required at this stage.

## Consumer-documentation implementation readiness

Apply the readiness-stage [shared documentation review](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/guides/consumer-interface-documentation-guide.md#shared-review-questions)
for selected interfaces. Inspect planned guide/binding changes, exact generation
inputs/outputs and supported tool versions, build/package feasibility, example
clients/fixtures/observers and qualification methods. Link approved document revisions
from the package manifest and record current compatibility evidence or unresolved
conditions here. Required tool or observation gaps make readiness inconclusive;
future production runs are not demanded at this stage. Preserve applicable Realization
Review and existing approval/task-generation gates; internal-only work records reuse.

Necessary Realization Review evidence belongs in the section below under
[Delivery-record independence](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/29-component-delivery-and-task-decomposition.md#delivery-record-independence).
Use these questions as the document-review method and record the actual assessment
here; keep the specification itself as current design. Work Package section 7
records its exact-scope approval separately from readiness authorization.

## Realization Review

Review each applicable `specification.md` as a Realization Specification before
approving implementation readiness. This is document review, not code review.
Use one row per exact specification version and scope, with necessary detailed
assessment and findings under that scope here. Identify inspected current content
with actual revisions or checked digests; no historical snapshot is required.

| Specification ID/version and exact content reference | Parent blueprint versions; language/platform/scope | Reviewer and date | Review evidence, conclusion and findings | Work Package contract approval reference |
| --- | --- | --- | --- | --- |
| No separate Realization Specification required | kernel-new-identity-gw@0.1.0; Rust 2024; native-independent bounded support | Codex, 2026-10-23 | Actual approved consumer contract already fixes exact Rust interfaces, traits, errors, bounds and redaction; existing Rust standards govern realization. No additional platform/library/driver contract is introduced. See assessment below. | NI-D01/06 remain effective; no specification approval is fabricated. NI-D07 owns readiness and structural exception only. |

- [x] The specification is specific, precise, accurate and comprehensive for
      its declared scope; dependencies, language/platform assumptions, paths,
      variants, invariants, errors and expected outcomes are substantiated.
- [x] Every applicable parent verification obligation is preserved by exact
      references/mappings. Necessary realization-specific obligations are
      added, with meaningful verification methods and stable target IDs.
      Neither fewer obligations nor invented tests to increase a count pass.
- [x] The document conforms to the blueprint; any changed observable contract
      has returned to its owning blueprint and applicable approval process.
- [x] Required review evidence is available, actionable document defects are
      resolved, and each exact reviewed version has effective explicit approval
      in Work Package section 7 for the current identified content and scope.
      Readiness authorization remains distinct; favorable review is not approval.
- [x] Material changes or stale governing references have renewed affected
      review/approval. If no specification is required, its non-applicability
      rationale is recorded instead of fabricated document approval.

Missing necessary evidence makes the affected verdict inconclusive and blocks
approval. Pending, rejected or stale Realization Review approval blocks dependent
implementation readiness. Do not apply the code-review `realized` result to
this document assessment. Implementation Review later examines code and tests.

For Gateway and I/O Driver scopes, also confirm:

- [x] Verified-data versus resource/passive-state responsibilities are identified;
      mandatory builders and permitted defaults/rejections are specified.
- [x] Applicable local failure ownership/naming, required phase/context,
      outward mappings, exposure/fallback and shared-support dependencies follow
      the [Driver-local requirements](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/6-requirements/04-construction-requirements.md#driver-local-verified-construction-and-failures).
- [x] Exact source homes, restricted callable documentation and distinct
      detection/conversion/boundary verification are planned. Inherited targets
      remain intact; non-applicability does not invent a value, error type or
      rejection. Unavailable necessary contract/API evidence blocks the affected
      verdict and approval rather than passing with a limitation.

For material Gateway platform mechanics, also confirm under the
[platform-mechanics rule](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/04-gateway-drivers.md#platform-mechanics-and-shared-adaptation-logic):

- [x] Shared/native responsibilities and a selected boundary or sufficient
      direct-use rationale are recorded. Each distinct exposed operation has its
      own contract, planned separate implementation home and focused tests.
      General structural exceptions do not waive that separation.
- [x] Coordinated resource binding, ownership/instance/temporal preconditions,
      required ordering and failure/cleanup responsibilities are substantiated.
      Target selection, runtime capabilities and unsupported-package impact are
      explicit; architectural provider choice remains Application-owned.
- [x] Necessary dependency/environment evidence and planned native/integrated
      verification support the specification's claims. Do not demand completed
      source tests before code exists, or accept a fake as native proof. Required
      missing evidence makes the affected verdict inconclusive and blocks approval.

For Gateway Driver implementation responsibilities, also confirm:

- [x] Verification methods follow [test isolation](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/06-testing.md#gateway-driver-test-isolation).
      Tested interfaces have real production consumers; any required extraction
      has ordinary construction binding and an identified owner/lifetime without
      forbidden retained state. Production defaults remain preserved.
- [x] Planned real-dependency, caller, binding and required native/boundary evidence
      can satisfy inherited obligations without private access or test controllers.
      Joined methods identify constituents and residual assumptions. Missing
      necessary contract/design evidence blocks affected approval; future source
      execution results are not required at this document-review stage.


### Exact scope, dependencies and specification applicability

| Concern | Inspected evidence and readiness conclusion |
| --- | --- |
| Actual source and reuse | Current new_identity/mod.rs has two bare-ULID marker declarations; tests.rs has two deterministic fixture structs and three named success tests. No Response exists. Retain the shared roles/future/ULID/Error, legacy identity API and example; change only declared Layout operations. |
| Separate specification | The consumer contract is already an approved Rust-specific source contract, including exact methods, traits, validation, Error literals and future type. The language-neutral blueprint adds paths/targets. Shared Rust02/03/06/12/23/24 govern implementation. No native, external library, alternate realization or platform contract remains to specify; no separate specification.md is required. This is the required non-applicability assessment, not a substitute document approval. |
| Public implementation feasibility | Existing ULID exposes its exact u128 through value(); Error/Kind and Error provenance support the selected assertions; shared Gateway roles and ResponseFuture have the required existing signatures. No new dependency/API or unsupported future Sync/Clone assumption is needed. |
| Dependency evidence | cargo metadata --locked --offline --format-version 1 succeeded on 2026-10-23. kernel_oss remains 0.6.0 at root. test_framework_oss 0.2.4 resolves to Git SHA 3cdd6602b4ff3646fff9c9d01ede5c2f9907abd2. Its actual is_ok!, is_error! and kernel_error_eq! macros were inspected; Error tests also check provenance explicitly. Root lock is unchanged. |
| Tools and host | rustc 1.98.1 (48a229cea 2026-09-01), cargo 1.98.1 (797e8a9bc 2026-08-05), host aarch64-apple-darwin. This is the available verification environment, not a new supported-platform restriction or proof of other targets. No runtime is required for deterministic ready-future fixtures. |
| Files/module structure | 34 files, 21 directories and 11 module joins finalized after NI-D06. Retained source parents are exact IDs. The two existing fixtures move to dedicated test-only homes with companions and are reused, not copied. Flat seam leaf is declaration-only; Response/builder share the parent-owned module. |
| Named structural exception | NI-F17 keeps eight existing teaching structs/builders and its RegisterUserUC trait in the existing runnable single-file example. Purpose, exact permitted edits and evidence are in the manifest. NI-D07 explicitly selected this exception; no production/test-support exemption is inferred. |
| Realization Review limits | No specification review approval is required when no specification exists. If implementation discovers a new material contract, return it to the blueprint/specification owner and reassess before affected work continues. No source-test result or review acceptance is claimed here. |

### Conditional applicability and source responsibilities

| Canonical checklist concern | Selected treatment and reason |
| --- | --- |
| Specialized guide | Gateway guide and bounded-contract guidance apply. Usecase, Driver, Protocol, Handler/Event, formal Value, Application, I/O and Client guides are not selected; those families are not changed boundaries. Parent-owned Response/builder are not independent Value/component types. |
| Driver dependency review / local verified values and native failure phases | Not applicable: no production Gateway/I/O Driver, resource acquisition, native operation or failure mapping is implemented. Deterministic test fixtures do not establish real-dependency or production-state evidence. Existing external Driver ordering remains a documentation fidelity obligation only. |
| Platform mechanics and operational separation | No platform/native call, handle, resource binding, fallback or cleanup is added. No fake test proves native behavior. An actual production adapter would require separate scope and governing assessment. |
| Source realization and versions | Root Cargo foundation remains its existing source project. One unversioned capability, no speculative realization/v1/v2 tree or second modern seam. NI-F02 alone uses the permitted declaration-only flat seam leaf. |
| Crate/entrypoint verification | Library exposures are checked externally through real public paths. Compiler fixture binary exits/output and the existing example main's assertions are explicit boundaries; no process server or startup lifecycle is introduced. |
| Orchestration / children / Handler / Event | Not applicable to NI-GW. No new Application registration, factory, event delivery, runtime or async/sync bridge. The existing example consumes a synchronous fixture and remains a teaching application under its named exception. |
| Source annotations | Manifest identifies exact controlled roles, Blueprint/type, direct targets and test sizes. NI-T12 is production-source inspection, not a unit-test measurement; NI-T17/18 include document review. Declaration-only private test barrel has no independent behavior claim and adds no invented role. |
| Generated/external artifacts | No generated production code. Existing metadata/sequence source/render are owned by 03 and linked from the manifest. Temporary compiler manifests, locks and output are under target/ only; exact creation and cleanup are planned below. |
| Consumer interface documentation | This slice is a Rust library, not CLI/HTTP/gRPC. Apply shared review questions to approved consumer doc, public Rust signatures, migration, packaging and actual test/example clients; no wire schema/help generator or three unrelated manuals are required. |
| Example exception | NI-D07 now approves the explicitly bounded exception; NI-D06 alone did not. It preserves the existing bounded lesson and its output/assertions, and waives only its source organization. No required behavior, privacy rule or test is waived. |

### Findings and correction verification

Readiness preparation corrected three concrete layout gaps: the existing two
inline test fixture types lacked mandatory dedicated homes/companions; retained
foundation rows had non-ID parent placeholders; and the example's retained
single-file shape needed explicit exception scope including its existing trait.
The final manifest now enumerates all paths/parents and exact fixture reuse; the
exception is visible in NI-D07 rather than silently effective. A cross-record
check also restored the distinct Work Package and full Blueprint Readiness
owners after a preparation-script destination error; no approved package body
or historical source evidence changed.

NI-D06-R01–R03 remain resolved in 04 and are not reopened by these source-layout
refinements. No material contract change is proposed. Readiness is ready for
explicit approval of the exact manifest, implementation plan and example
exception; required task generation/implementation approvals remain separate.

#### NI-D07 review corrections

The subsequent fresh evidence-based agent review identified NI-D07-R01/R02.
The correction instruction authorized correction only; the later separate
“approved” supplies NI-D07. Neither statement authorizes source work.
Reviewed pre-correction content identities were manifest SHA-256
`dc5a5d8a0f3f93006eef6344279e48006c5cd354e66b90c5a064be40386eda14`
and readiness SHA-256
`2b18816526516e7d099902783c93319583c87c356829ea7e53f2530fc2f3ddba`.
Earlier structural/integrity checks are retained with their actual scope; they
did not establish that the dependency sequence or test naming was correct.

| Finding | Requirement and demonstrated problem | Correction | Correction verification / conclusion |
| --- | --- | --- | --- |
| NI-D07-R01 — Medium | The canonical readiness checklist requires dependency order ready for task generation. The manifest scheduled NI-F05 before owning module exposure, NI-F04 before its fixture subtree, and included later NI-F08 as a fixture predecessor. | Manifest order 2 now groups NI-F01–05 and NI-F30–34 into one coherent source/verification batch; NI-M07 is a later reuse relationship, not a prerequisite for creating shared support. The procedure below follows that same order. | Correction check passed: all 34 IDs occur once across four batches; all 11 module joins preserve connected-before-verification ordering, and 06 follows that sequence. Expected named discovery is required; no future test result is claimed. |
| NI-D07-R02 — Low | Rust06 Rule 7 requires outcome/model suffixes. All 24 new name entries lacked them; the retained asynchronous success name used the synchronous suffix. | Every planned name below follows the required suffix; the existing asynchronous name has an explicit old-to-new mapping. Public synchronous/asynchronous Error cases are separately named. All existing behaviors and the guarded census remain preserved. | Correction check passed: all 28 names are unique within their Layout IDs, have correct outcome/model suffixes and preserve the selected coverage. The exact one-name migration is recorded; the guarded census and current source are unchanged. |

Both are direct planning corrections. No public interface, behavior, target,
source path, component, dependency or approved blueprint file changes. The current
readiness result applies to the corrected candidate only after the checks above
and the final integrity checks passed. NI-D07 was subsequently approved. Actual correction
results are recorded at the end of this document, not inferred from this table.

## Implementation plan

Keep the bounded implementation procedure here, reusing exact package and Layout
identities. Identify affected interfaces/behavior, dependency order, operations,
preservation, planned tests/validation and remaining gates. Include the detail
needed to review the selected work; these preparation steps are not generated
executable task rows. Use a separate plan only for a demonstrated review need,
with its exact owner linked here rather than duplicating the procedure.

- [x] Blueprint readiness was completed and explicitly approved.
- [x] Every applicable Realization Review above is complete and explicitly
      approved for the selected specification version and scope before this
      implementation-readiness decision; blueprint approval alone is insufficient.
- [x] The authoritative source-layout manifests were finalized after blueprint approval.
- [x] This Source Implementation Readiness checklist was approved before the task matrix was generated. **NI-D07 approved before 07-task-matrix.md generation; source execution remains NI-D08.**
- [x] Every component implementation checklist is complete or explicitly blocked/deferred.
- [x] Missing or stale governing blueprints, contracts, specifications, or target namespaces block the affected component.
- [x] The planned dependency order and task dependencies are defined and ready
      to be encoded in the task matrix after this checklist is approved.
- [x] Each implementation component has a linked source-layout manifest.
- [x] Every component-family decision in the manifest is answered `yes`, `no`,
      `blocked`, or `deferred`; no family row is blank.
- [x] The manifest enumerates exact source directories and files, their
      operations, roles, expected contents, parent modules, public surfaces,
      forbidden contents or explicit `none` decisions, test companions, and
      governing language specifications.
- [x] Each selected manifest has complete planned values and required joins for
      the canonical template's Source annotation manifest and Generated and external
      artifact manifest sections, linked above. Required omissions are readiness
      gaps; any permitted non-applicability has an explicit scope rationale.
- [x] The planned source layout distinguishes seams, implementations,
      requests, responses, Value Objects, Entities, Strategies, Handlers,
      Gateway Drivers, Gateway Protocols, I/O Drivers, I/O Protocols, I/O
      Adapters, Client Drivers, Application boundary, composition, registrations,
      barrels, and tests when those responsibilities apply.
- [x] The applicable canonical source-layout recipe is selected for every
      family, and every non-applicable family has an explicit reason.
- [x] Concrete realizations use the home required by the applicable family
      recipe. Under the [Gateway Driver project and realization rule](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/guides/component-delivery-source-layout-guide.md#gateway-driver-project-and-realization-rule),
      the Driver project itself supplies the realization boundary; its bounded
      seam-specific child modules need no nested `realization/` unless multiple
      side-by-side realizations of one bounded implementation require it.
      Other families retain their governed `realization` homes, and no
      speculative `v1` directory has been created.
- [x] If side-by-side versions are required, the original is planned under
      `v1`, the new version under `v2`, and the parent module is an explicit
      version barrel with a selected version recorded.
- [x] Executable modules have planned test companions, and barrel-only or
      flat-file exceptions are explicitly justified.
- [x] Executable crate roots and process entrypoints have an identified
      verification boundary covering startup, lifecycle, final result or exit
      mapping, and owned executable behavior.
- [x] Any `seam.rs` flat leaf satisfies the unversioned declaration-only seam
      rule and is recorded with its Layout ID and manifest permission.
- [x] The seam is implemented or scheduled before its realization where required.
- [x] Default and alternate implementations are distinguished from the seam.
- [x] Application registration work is distinct from the underlying implementation.
- [x] Supported execution environments and platform assumptions are recorded.
- [x] No implementation task silently introduces an unapproved contract, state rule, lifecycle rule, or ownership change.
- [x] For an Orchestration Usecase, every child seam is identified and its
      Application construction and injection path is ready.
- [x] Orchestration composition is acyclic, bounded, and reviewable; no
      concrete child construction or selection is deferred into `execute`.
- [x] Parent and child sync/async execution models are compatible without
      hidden blocking or an unapproved execution environment.


### Source contract and precise realization

Stable symbols/heading names are edit authority; recheck current content before
applying any edit. The manifest owns all exact file paths; the sequence below is
preparation order, **not generated executable task IDs**.

NI-F01 becomes a declaration/re-export barrel:

```rust
mod response;
mod seam;
pub use response::{NewIdentityResponse, NewIdentityResponseBuilder};
pub use seam::{AsyncNewIdentityGW, NewIdentityGW};
#[cfg(test)]
mod tests;
```

NI-F02 imports the real shared roles from crate::gateway and the parent-exported
NewIdentityResponse. It declares exactly the following bounds, no bodies:

```rust
pub trait NewIdentityGW: VoidGateway<Response = NewIdentityResponse> {}
pub trait AsyncNewIdentityGW: AsyncVoidGateway<Response = NewIdentityResponse> {}
```

NI-F03 imports crate::error::{Error, Kind}, crate::ulid::ULID and standard fmt.
The two data fields are private. Response derives Clone, PartialEq, Eq; builder
derives Clone, Default; manual fmt::Debug implementations emit the exact fixed
redactions in the approved guide. Send/Sync remain automatic, never unsafe impls.

| Symbol | Exact behavior / visibility |
| --- | --- |
| NewIdentityResponse | pub struct with private identity: ULID; no other field |
| NewIdentityResponse::builder() | pub, returns NewIdentityResponseBuilder by calling its new() |
| NewIdentityResponse::identity(&self) | pub, returns &ULID; no mutable accessor |
| NewIdentityResponseBuilder | pub struct with private identity: Option<ULID>; Default leaves None |
| NewIdentityResponseBuilder::new() | pub, infallible; delegates to Self::default() |
| NewIdentityResponseBuilder::identity(mut self, identity: ULID) | pub consuming setter -> Self; assign Some(identity), no validation |
| NewIdentityResponseBuilder::try_build(mut self) | pub consuming finalizer -> Result<NewIdentityResponse, Error>; call private field validator, then construct Response |
| validate_identity(&mut self) | private field validator -> Result<ULID, Error>; take pending candidate, reject absence, then reject value()==0, otherwise return the exact ULID |
| fmt::Debug for Response | Exactly NewIdentityResponse([REDACTED]) |
| fmt::Debug for Builder | Exactly NewIdentityResponseBuilder([REDACTED]) for None/nil/valid |

Exact failure constructors, with initially absent provenance:

```rust
Error::for_system(
    Kind::ProcessingFailure,
    "A new identity response requires an identity.",
)
Error::for_system(
    Kind::ProcessingFailure,
    "A new identity response cannot contain a nil identity.",
)
```

No public Response constructor/default/literal, additional conversion, Value impl,
Copy/Hash/order/Display/parsing/serialization, implicit candidate, generation,
clock/entropy, I/O, logging or provenance mapping. No stringify/reparse. Do not
add a universal Response trait or change general ULID nil behavior. Private field
validation is exercised through try_build, not called by tests.

NI-F30–34 reuse the two existing fixture names in their required module homes.
One private Result<NewIdentityResponse, Error> stores each configured outcome;
new(outcome) is infallible and pub(crate) inside test-only modules. Sync execute
clones that result; async execute clones it into an owned boxed Send ready
future. Parent unit/consumer files import actual Kernel types; child modules use
those parent bindings. NI-F04 and NI-F08 load the same value barrel through their
manifested path attributes. No private production fields become accessible and
no production module declares this support subtree. Each executable fixture
module has its mandatory tests.rs; free ready-future polling functions may remain
in the owning test file. Their inputs use real Response/ULID/Error and ordinary
fixture construction, never fixture field literals. Companion assertions execute
in both library and external test crates, sharing one source definition.

NI-F17 changes imports, the fixture's type Response, its execute finalization,
and RegisterUser::execute's payload extraction. Keep its current builder and
configuration checks; execution constructs the Gateway Response with
NewIdentityResponse::builder().identity(self.identity).try_build(). The consumer
uses *response.identity() for its existing RegisteredUser construction. Keep
main's identity ULID::from_parts(1, 42), canonical email and exact identity
assertions, no stdout/stderr, and existing Error propagation via ?. Add only
annotations governing the migrated Gateway implementation; no broader example
redesign, production Driver or generation algorithm.

### Dependency-ordered preparation procedure

1. After NI-D07 approval only, generate the task matrix from every exact Layout
   operation/target and the following dependency order. Present separately any
   implementation-authorization decision; no source step starts merely because
   the task matrix exists. Keep release NI-D05 independent.
2. After that authorization, recheck source/dependency/dirty state and run the
   discovery guard before test additions. Retain NI-F06/07/25–29 unchanged;
   these are prerequisites and preservation checks, not changed source targets.
3. Complete one coherent core source/verification batch: NI-F01, NI-F02, NI-F03,
   NI-F04, NI-F05, NI-F30, NI-F31, NI-F32, NI-F33 and NI-F34. Connect declarations,
   public exports, extracted fixtures and required companions before collecting
   core test evidence. Preserve the three existing behaviors using finalized
   nonzero Responses; retain two synchronous names and apply the one asynchronous
   rename below. Add the separate failure cases. Require the expected named tests
   to be discovered and run; zero selected tests never establish correctness.
   Every Layout ID retains separate contents, annotation and acceptance evidence.
4. With the core connected, add NI-F08 public consumers and NI-F09–16 compiler
   harness/controls against the actual library. NI-F08 supplies public parent
   imports and reuses the fixture source already connected under NI-F04. It is
   not a prerequisite for creating that subtree. Keep synchronous/asynchronous
   Error cases separately named. Add no copied Kernel contract or compiler-test
   framework/dependency.
5. Update/run NI-F17 within the approved exception and apply the exact
   documentation/package changes in NI-F18–24 after the public controls are
   available. Leave Cargo.lock/version/dependencies and NI-F06/07/25–29 unchanged.
   Review source diff against the manifest, all untracked paths and annotations.
6. Run targeted/full checks and preserve outputs with source/dependency identity.
   Inspect all 18 blueprint targets and each Layout/module/annotation using the
   official Implementation Review and traceability checklist. Populate actual
   comparison only with inspected facts; resolve findings before acceptance.
7. Obtain bounded component acceptance in its prepared record, then execute the
   separate 09 qualification method against that exact state. Apply the complete
   closure checklist; reconcile all mirrors and retain owned external obligations.
   No facade/Application/Identity acceptance or release follows from OSS closure.

### Individual test cases and assertions

The component NI-TEST entries group planning, not acceptance. Each concrete case
below remains individually identifiable in implementation annotations and actual
results. Use existing test_framework_oss result assertions for the operation
under test. For Error results assert the complete audience/kind/message and
explicitly absent or exact existing provenance. Setup may use expect with its
reason. No private helper/state access or behavioral copies.

| Test scope / proposed function | Path/outcome | Targets | Evidence |
| --- | --- | --- | --- |
| NI-F05 builder_entry_points_reject_missing_identity_error | Response::builder, Builder::new and Default each reject missing input | NI-T01 | Same complete exact missing Error per entry point; bounded same-construction-outcome table |
| NI-F05 nil_identity_error | Nil supplied through setter | NI-T02 | Exact nil Error with no provenance |
| NI-F05 nonzero_boundaries_preserved_success | Numeric 1, u128::MAX and zero timestamp/nonzero payload | NI-T03 | Exact borrowed stored Value for each equivalent nonzero class |
| NI-F05 later_valid_candidate_replaces_nil_success | Nil then valid | NI-T04 | Success contains second candidate |
| NI-F05 later_nil_candidate_replaces_valid_error | Valid then nil | NI-T04 | Exact nil rejection, no successful fallback |
| NI-F05 later_valid_candidate_replaces_valid_success | Distinct valid values | NI-T04 | Success contains last Value |
| NI-F05 cloned_empty_builder_error | Clone empty pending state | NI-T05 | Both finalizations reject missing |
| NI-F05 cloned_nil_builder_error | Clone nil pending state | NI-T05 | Both reject nil |
| NI-F05 cloned_valid_builder_is_independent_success | Clone then replace one branch | NI-T05 | Each finalizes its own configured candidate |
| NI-F05 response_clone_preserves_equality_success | Clone finalized Response | NI-T06 | Clone equals original and exact payload |
| NI-F05 distinct_response_values_are_unequal_success | Two valid distinct Values | NI-T06 | Inequality follows field equality |
| NI-F05 response_debug_redacted_success | Finalized valid Response | NI-T11 | Exact fixed Debug text, no identity |
| NI-F05 builder_debug_redacted_in_each_state_success | Empty/nil/valid pending states | NI-T11 | Same exact fixed Debug text; one redaction outcome |
| NI-F05 copied_identity_cannot_mutate_response_success | Copy accessor Value, replace local copy | NI-T16 | Original Response unchanged; accessor type &ULID |
| NI-F04 execute_returns_new_identity_success | Existing sync test name retained | NI-T07/13 | Real marker returns finalized nonzero Response |
| NI-F04 trait_object_execute_returns_new_identity_success | Existing boxed marker test name retained | NI-T07/13 | Exact Response through trait object |
| NI-F04 execute_returns_new_identity_success_async | Existing asynchronous behavior retained under its corrected name | NI-T08/13 | Actual ResponseFuture completes with exact Response |
| NI-F04 preserves_provenance_error | Configured synchronous bounded Error with provenance | NI-T09 | Entire Error unchanged through execute |
| NI-F04 preserves_provenance_error_async | Same Error contract through ready future | NI-T09 | Entire Error unchanged after completion |
| NI-F08 public_response_dispatch_success | Public synchronous marker and base import, Arc coercion | NI-T07/13 | Real external crate sees exact Response type/identity |
| NI-F08 public_response_dispatch_success_async | Public asynchronous marker/base/future imports | NI-T08/13 | Real Send future; no Sync/Clone demand |
| NI-F08 public_error_passthrough_error | Public synchronous marker/base Error path | NI-T09/13 | Exact original Error/provenance through execute; result recorded separately |
| NI-F08 public_error_passthrough_error_async | Public asynchronous marker/base/future Error path | NI-T09/13 | Exact original Error/provenance after completion; result recorded separately |
| NI-F08 public_response_bounds_success | Compile-time generic assertions | NI-T11/16 | Response Clone+Eq+Debug+Send+Sync; Builder Clone+Default+Debug+Send+Sync; each marker shareable |
| NI-F32 configured_response_is_repeatable_success | Actual synchronous fixture constructor then repeated execute | NI-T07 | Same finalized Response; no fixture field access |
| NI-F32 configured_failure_preserved_error | Actual synchronous constructor with Error/provenance | NI-T09 | Complete Error unchanged on repeated calls |
| NI-F34 configured_response_is_repeatable_success_async | Actual asynchronous fixture constructor then completion | NI-T08 | Same finalized Response across invocations |
| NI-F34 configured_failure_preserved_error_async | Actual asynchronous constructor then completion | NI-T09 | Complete Error/provenance unchanged |

All 28 entries name planned source tests, not executable task IDs. Rust06 Rule 7
requires `_success`/`_error` for synchronous outcomes and
`_success_async`/`_error_async` for asynchronous outcomes. The public Error-case
split names the two execution-model observations already required by NI-T09/13;
it adds no behavioral target, source file or independently governed component.

Existing-name migration in NI-F04, to apply only during authorized implementation:

| Current source name / historical evidence identity | Planned source name | Preservation |
| --- | --- | --- |
| execute_returns_new_identity_success | execute_returns_new_identity_success | Synchronous success behavior/name retained; replace nil-success data with finalized nonzero Response |
| trait_object_execute_returns_new_identity_success | trait_object_execute_returns_new_identity_success | Boxed marker success behavior/name retained; same payload migration |
| async_execute_returns_new_identity_success | execute_returns_new_identity_success_async | Asynchronous success behavior retained; normalize the model suffix and migrate the payload |

The guarded `tests/test-coverage-baseline.tsv` lists the NFC/URL/RepositoryLink/
Procedure slice and contains none of these New Identity names. Do not edit that
census or lower its floors. The single asynchronous rename is a local source-test
identity change, not removal of its behavior or a public API change. Historical
outputs retain the name actually run; future results use the new name and this
mapping. No source rename has occurred during readiness correction.

No new source test pretends to prove no generation/I/O (NI-T12), external sequence
atomicity (NI-T17) or availability/delivery (NI-T18). Those have source/document
review and external ownership as applicable. No unrelated stable test or census
is weakened or removed. Fixtures test source contracts, not real monotonic issuance.

### Compiler controls and process boundaries

NI-F09 uses env!("CARGO"), edition 2024, the actual root path dependency and an
isolated workspace/output under target/new-identity-contract-<process-id>/.
Safely escape the TOML path including spaces; use process arguments without shell
interpolation. Generate its isolated lock offline; it is not the root locked
resolution. Reuse the existing Logger harness approach without refactoring it.
Remove stale outputs, clean the temp tree on normal return and unwinding, and
keep nested build output separate from the root Cargo target to avoid lock waits.
Do not create a named cleanup/support type inline merely to evade Rust23; use the
existing bounded catch_unwind/free-function cleanup pattern or separately assess
any newly necessary type home before adding it.

Build NI-F10 first. Run its binary directly; require exit success and empty
stdout/stderr. It exercises actual public construction, exact missing/nil Errors,
nonzero payload/accessor and fixed Debug/type assertions. Only then build each
negative independently; require failure with intended diagnostic and obligation,
not dependency/import/syntax failures. Each binary root contains no new named
implementation/support type requiring extra module homes.

| Layout | Exact rejected form / intended reason |
| --- | --- |
| NI-F11 | NewIdentityResponse { identity: ULID::nil() }; E0451 private field |
| NI-F12 | <NewIdentityResponse as Default>::default(); E0277 missing Default |
| NI-F13 | Attempt assignment through the &ULID returned by identity(); E0594 for assignment to *response.identity(); inspect the immutable-borrow diagnostic and reject unrelated causes |
| NI-F14 | fn old(g: &dyn NewIdentityGW) -> Result<ULID, Error> { VoidGateway::execute(g) }; E0308 owned Response/raw ULID mismatch |
| NI-F15 | A generic Copy bound required for NewIdentityResponse; E0277 |
| NI-F16 | A generic Hash bound required for NewIdentityResponse; E0277 |

Source review also checks the other explicitly prohibited public traits and
construction paths; six selected negatives are not a claim of exhaustive type
proof. No universal failure simulator, production proxy or test-only exposure.

### Precise documentation and packaging edits

Apply only with the implemented source, and recheck stable headings first.
Preserve approved behavior/revision, original approval identities and immutable
0.6.0 release history. Working-source availability is not a new crate/tag version.

**NI-F18 — consumer README:** replace the opening status paragraph with:

> Design status: **approved**. The owned Response and builder described here are
> implemented in the current unreleased source. Released Kernel OSS 0.6.0 still
> returns bare `ULID` from both identity Gateway markers. No release containing
> this design is identified here. Contract revision 0.1.0 is not a crate version
> or Git tag.

Replace the lead-in above the API notation with:
“The two Response names are unavailable in released Kernel OSS 0.6.0. The
following is interface notation for the implemented unreleased design; method
bodies are intentionally omitted.” Keep the signature-only fence as text.
Add a separate compilable rustdoc example in NI-F03 using public imports,
ULID::from_parts(1, 42), builder finalization and exact accessor assertion.
Add the equivalent complete Rust block under consumer guide Construction,
including imports and an expect("nonzero identity finalizes") setup assertion.
Change no error, trait, nil, ordering, migration or scope clause. Update current
package hash and record bounded doc-impact review when these availability/example
changes occur; do not rewrite the NI-D06 historical reviewed hash to imply it
covered new bytes. No new semantic approval is required for truthful implementation
status and behavior-identical checked examples; a material change returns to owner.

**NI-F19 — docs index:** replace only the Identity row with:

```text
| Identity | [New Identity Gateway — implemented in unreleased source; unavailable in 0.6.0](gateway/new_identity/README.md) | Owned Response construction, invariants and migration; released 0.6.0 still returns bare ULID. |
```

**NI-F20 — catalog:** in Kernel Gateway Marker Seams, replace each new-identity
row's Response cell `ULID` with `NewIdentityResponse (unreleased source; 0.6.0: ULID)`.
Keep the other cells and all unrelated rows. Immediately after that table replace
the current future-contract paragraph with:

```markdown
The [New Identity Gateway consumer contract](gateway/new_identity/README.md)
describes the owned Response design implemented in unreleased source. Released
Kernel OSS 0.6.0 still returns bare ULID. Implementations must finalize
`NewIdentityResponse`; callers read its `identity()` accessor. This is a breaking
source-contract change; the deprecated `gateway::identity::IdentityGateway`
retains its existing raw-ULID API.
```

In Requests And Responses add one row for NewIdentityResponse with path
kernel_oss::gateway::new_identity::NewIdentityResponse, role “Gateway response
(unreleased source)”, builder “builder()”, Used By the two existing marker names;
add one row for NewIdentityResponseBuilder with its exact same-module path, role
“Parent-owned builder (unreleased source)”, construction “new() / Default” and
Used By “NewIdentityResponse”. Do not change ULID's foundational row, unrelated
request entries or compatibility paths.

**NI-F21 — docs/testing.md:** after the Logger fixture/discovery paragraph insert:

> New Identity Gateway Response behavior is tested in
> `src/gateway/new_identity/response/tests.rs`; marker tests remain in
> `src/gateway/new_identity/tests.rs`. Those marker tests and
> `tests/new_identity_consumer.rs` reuse the same test-only fixtures under
> `src/gateway/new_identity/tests/value/`, each with a sibling test companion.
> `tests/new_identity_compile.rs` compiles the actual library using the fixtures
> in `tests/fixtures/new_identity/`. A positive binary executes silently before
> intended privacy, Default, mutation, raw-ULID result, Copy and Hash rejections
> are checked. Run `cargo test --test new_identity_compile --locked --offline`.
> Generated manifests, lockfile and isolated output remain under
> `target/new-identity-contract-<process-id>/` and are cleaned on normal return
> and assertion unwinding. The temporary lock is not the root locked resolution.
> Format these fixture roots explicitly with Rust edition 2024. Preserve the
> existing guarded test-discovery census and required behaviors.

**NI-F22 — root README:** in Shared seams immediately after its Gateway marker
paragraph insert:

```markdown
The New Identity Gateway's owned Response evolution is implemented in
unreleased source; the installation tag 0.6.0 above still returns bare ULID.
See the [New Identity contract](docs/gateway/new_identity/README.md) for exact
construction, boundaries and the breaking migration.
```

Add an Architecture and reference documentation bullet using that same link,
labelled “New Identity Gateway”, describing “owned Response and builder,
unreleased-source availability and migration.” Keep Add the crate and actual
0.6.0 changelog links unchanged; do not imply 0.7.0 is selected.

**NI-F23 — CHANGELOG:** insert before the existing 0.6.0 heading:

```markdown
## Unreleased

### Changed

- Breaking: `gateway::new_identity::{NewIdentityGW, AsyncNewIdentityGW}` now
  use the finalized owned `NewIdentityResponse` in working source. It contains
  one non-nil existing Kernel ULID. Implementations finalize it through
  `NewIdentityResponse::builder()` or `NewIdentityResponseBuilder::new()`;
  callers read `identity()`. Missing and nil candidates return bounded
  System/ProcessingFailure Errors. Existing raw-ULID implementations and callers
  require migration; no automatic adapter is supplied.
- The deprecated `gateway::identity::IdentityGateway`, shared Gateway roles,
  `ResponseFuture`, general ULID and Error/provenance behavior are unchanged.
- See the [New Identity contract](docs/gateway/new_identity/README.md). Released
  0.6.0 remains immutable and does not contain this API. No new release version
  or tag is selected by this entry.
```

**NI-F24 — Cargo.toml:** in package.include immediately after `/docs/**/*.puml`
add exactly `/docs/**/*.toml` and `/docs/**/*.svg`, preserving list syntax. No
version/dependency/lock change. Verify every NI-PKG01–05 path ships and the
0-plan/ delivery directory does not. No generator/schema/dependency is added.

No diagram/metadata behavior edit is planned: the five-file approved package
remains the design authority. Consumer availability/snippet changes require the
bounded package identity update above; the diagram source/render must still
match. No maintained source/doc receives Work Package/task/Standards backlinks.

### Planned verification, preservation and evidence

From the actual root after implementation, run:

```sh
python3 tools/test-layout/verify_test_coverage_baseline.py
cargo test --lib gateway::new_identity:: --locked --offline -- --list
cargo test --test new_identity_consumer --locked --offline -- --list
cargo test --lib gateway::new_identity:: --locked --offline
cargo test --test new_identity_consumer --locked --offline
cargo test --test new_identity_compile --locked --offline
cargo test --lib gateway::identity:: --locked --offline
cargo fmt --all --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --all-targets --locked --offline
cargo test --doc --locked --offline
cargo check --examples --locked --offline
cargo build --release --locked --offline
cargo doc --no-deps --locked --offline
cargo package --list --allow-dirty --locked --offline
python3 tools/test-layout/verify_test_coverage_baseline.py
rustfmt --edition 2024 --check tests/fixtures/new_identity/*.rs
git diff --check
git status --short --untracked-files=all
git ls-files --others --exclude-standard
```

Run the discovery guard before test additions too. All required checks must pass;
negative fixture builds must fail only within the passing compiler suite for the
intended obligation. Inspect both test listings against the named inventory and
owning module/consumer paths: every planned case must be discovered, including
the shared fixture companions in both harnesses. Missing names or zero selected
tests are failed evidence even when Cargo exits successfully. Preserve all names
fixed by the guarded census and all existing discovery floors; apply only the
explicit New Identity asynchronous rename above. New helper companion tests do
not substitute old parent verification.
Do not weaken unrelated URL/NFC/Error/Handler/Logger tests. cargo doc's known
existing URL::value link warning is an unrelated limit, not a new API failure;
inspect output for any new warnings rather than suppressing them. No package
publication or install follows from package-list verification.

Check package-list inclusion for all five exact package paths, no 0-plan files,
and no dependency/manifest-version delta. Test the new consumer guide's complete
Rust example using rustdoc against the actual built library artifact, with its
matching dependency lookup directory; signature-only text is not executable.
Use the same public example in NI-F03 so cargo test --doc exercises it normally.
Validate local Markdown links/anchors, tables/fences, metadata, PlantUML source/
SVG correspondence, expected paths, annotations and whitespace for new untracked
files as well as tracked diff. Skip AppleDouble files. No new production output,
network/native call or sequence resource should appear in source review.

Qualification is separate: execute the exact 09 cases after component acceptance,
including cargo run --example gateway_usecase_composition --locked --offline
(success, silent, exact existing identity/email assertions) and the public
positive/error consumer binary with guide checks. Do not relabel source test
summaries as qualification runs; record the actual executions/output/observations
under 09 and reconcile all selected targets. External Driver, facade, Application
and product qualification remain outside OSS acceptance and unclaimed.

Bind each actual command/review to git HEAD plus actual working patch and hashes
of all relevant untracked files, Cargo.toml/Cargo.lock identities, rustc -Vv,
cargo -V and resolved sources. Record individual Layout/target results in their
actual comparison/review/acceptance owners; grouped task rows map them without
merging results. The acceptance structure is already [prepared](components/NI-GW/acceptance-record.md).
Source tests, Implementation Review, source-layout acceptance, component acceptance,
qualification and closure remain distinct. A future release requires NI-D05 and
separate publication authority, a tested immutable source/dependency identity,
and actual downstream adoption evidence; no old test result qualifies new bytes.

## Source traceability plan

- [x] Source annotations identify the governing blueprint or specification, role, and applicable target IDs.
- [x] Source tests identify the governing artifact and target IDs.
- [x] Test size and other required source-test metadata are planned according to the Rust or applicable language standard.
- [x] Each repeated source artifact and test is individually enumerable in its component record.
- [x] A source artifact or test has its own task row only when it has an independent boundary, dependency, acceptance condition, or review obligation.
- [x] A test is planned for one core logical path, invariant, or bounded outcome, unless a documented same-boundary exception applies.
- [x] Error tests are planned to verify the complete applicable error contract.
- [x] Implementation-specific paths and invariants have their own targets when required.
- [x] Orchestration tests cover applicable child invocation count and order,
      child failure and continuation, aggregation, empty operations, repeated
      invocation, Usecase-event delivery and event-delivery failure when
      applicable, and concurrent invocation when the seam permits it.
- [x] When Usecase-event delivery is in scope, the direct boundary-specific
      event Handler implementation, owning boundary, output-resource lifecycle,
      formatting/output behavior, and Kernel Error mapping are planned. No
      separate observer or delegation component is assumed.
- [x] When Usecase-event delivery is in scope, the Handler blueprint and
      `direct-response` or `dedicated-event` input mode are approved. A
      `dedicated-event` Handler has a mandatory approved nested event Value
      blueprint whose metadata identifies the parent Usecase and related
      Handler.

## Review and validation plan

- [x] The Source Realization Traceability Review Checklist is identified for use.
- [x] The Implementation Review Template is identified for the review record.
- [x] Required validation commands are known.
- [x] Platform-specific checks are identified where applicable.
- [x] Application and I/O qualification cases are identified separately when in scope.
- [x] Planned acceptance boundaries identify every individual artifact/target;
      later generated task/group rows map to those entries without merging claims.
      No executable task matrix is generated before its gates.
- [x] Each acceptance record has the required fields before implementation begins.
- [x] Source tests are planned inside their implementation component unless a separate governed test boundary is approved.
- [x] No implementation task is ready when its source location is only a broad
      directory or its expected file contents are unspecified.
- [x] The planned source layout follows the applicable language module
      organization specification.
- [x] An applicable language module-organization specification or approved
      Realization Specification exists; otherwise the component is blocked
      or has an approved exploratory decision.
- [x] Every task that changes source structure identifies its Layout IDs or
      exact source-layout paths.

## Readiness result

- [x] `ready` — preparation approved at NI-D07 before subsequent task generation;
  implementation still requires explicit NI-D08 authorization.
- [ ] `blocked`
- [ ] `deferred`

Reviewer: Codex. Date: 2026-10-23.
Decision record: [NI-D07](00-work-package.md#ni-d07--exact-final-layoutreadiness-approval-subject),
resolved/approved. Exact approved inputs are retained there, including the
named NI-F17 example structural exception. Seven tasks exist in 07; NI-TASK01–04
now have actual source/review evidence at their owning records. Human component
acceptance and qualification acceptance are recorded; bounded closure is now recorded. This readiness result does not
claim those later outcomes; NI-D08 supplied source permission separately.

### Readiness-stage commands actually performed

- cargo metadata --locked --offline --format-version 1: passed; actual source
  and test-framework identity inspected as recorded above. No root lock change.
- python3 tools/test-layout/verify_test_coverage_baseline.py: passed, discovery
  rust=544, affected_rust=164, doctests=62, python=18, affected_python=18.
- rustc -Vv and cargo -V: exact verification host/tool versions above.
- Source inspection: existing markers, three stable tests/two fixture types,
  legacy seam, composition example, shared ResponseFuture/ULID/Error and package
  include patterns. These checks establish feasibility, not future API results.
- Approved five-file package hashes and original consumer-body prefix checked
  unchanged; final manifest/acceptance/template/link/inventory checks must also
  pass before this gate is presented. Detailed integrity results follow.

No new-API compiler suite, source review, component acceptance, composed
qualification or publication is claimed by the baseline checks.

### Checked source/dependency identity

Baseline root HEAD/tag 0.6.0: 8b019e0066aec82b14cf47487b84ccddf78ea9e3.
The tracked source, tests, examples, tools and dependency files have no delta
from that revision. New planned source paths are absent. Readiness records and
the five-file blueprint are current uncommitted inputs, not part of tag 0.6.0.

| Input | SHA-256 of inspected current bytes |
| --- | --- |
| Cargo.toml | 9b3efc1b8e72a510166febe08509a3bf835cb55d886d43afcc5caa8ef1d9e40a |
| Cargo.lock | 9c9c64da4ad8db6fa588ddcf7970dd11b31f426ce51e143bd6f9eee0d3ef880c |
| src/gateway/new_identity/mod.rs | 98e7b76fa4268c45c905d12597015ad28e811c4900f783b272e8ef43f8245220 |
| src/gateway/new_identity/tests.rs | 624aee29f7fbc132b28faf77f54d050357494e7d0cca53a2d9d73e4b1bcd0485 |
| src/response/mod.rs | 7faf25e9f448e9e439d553cafea3136be5ce8e2838036c879ceff18d59d0493e |
| examples/gateway_usecase_composition.rs | 81f91c17605b493660d5ec03faedb43c35606533b74745358eceaf265d0d0373 |
| 0-plan/1-task/new-identity-owned-response/components/NI-GW/source-layout-manifest.md (exact NI-D07 approved input, before lifecycle mirrors) | 97524f6a963fd37d323365fce7b00dfe993b6c3c98f3b1208760fb1c25f7fedb |

The source-layout hash identifies the exact approved NI-D07 input, not bytes
after approved-status mirrors. The plan, paths, operations and exception are unchanged;
Work Package section 7 identifies this readiness file after final integrity
checks. Approval changes status mirrors, not the approved planned paths/behavior.
Material plan changes require affected review and renewed approval.

### Final preparation integrity result

2026-10-23: passed the complete canonical question inventory and all 34 Markdown
files (including untracked records) for local links/anchors, table widths, fences
and whitespace. Verified 34 file IDs, 21 directory IDs, 11 module relationships,
19 planned annotation entries, individual acceptance fields for 34 files/18
targets, and 42 pinned Standards paths against the actual governing Git object.
All five NI-D06 approved hashes and the approved consumer-body prefix remain
unchanged. Existing source/dependency files and the Git index remain unchanged.
`git diff --check` passed; untracked content was checked separately.

`cargo package --list --allow-dirty --locked --offline` passed for current
packaging feasibility: current Markdown/PlantUML files are included; 0-plan/
records are excluded. As predicted, blueprint.toml and sequence.svg are absent
under the pre-implementation include rules. NI-F24 subsequently added their
exact include patterns; actual source-stage inclusion is verified in the
Implementation Review. This readiness-stage result is not release evidence. AppleDouble files are
ignored throughout this assessment.

The bounded plan issues described above were corrected before NI-D07 approval.
At that preparation checkpoint NI-D08 implementation permission and separate
NI-D05 release selection/publication remained. NI-D08 was subsequently approved
and source implementation/review is complete. Human component acceptance is now
recorded; separate qualification procedures passed and were accepted, and
bounded closure is recorded at its own owner. No source work occurred during readiness preparation.

### NI-D07 correction re-review result

2026-10-23: NI-D07-R01 and NI-D07-R02 are corrected and verified in the
current planning candidate. This is an agent correction check, not an
independent human approval or a source-realization result.

- Dependency checks passed: 34 file IDs appear exactly once across four ordered
  batches; all 11 module relationships connect required children before their
  consumers' verification. The retained, already-declared NI-M01 parent is
  explicitly distinguished from new module wiring. Core acceptance waits for
  its complete batch; external reuse follows it.
- Naming checks passed: 28 individually named cases have valid outcome/model
  suffixes and no duplicate within a Layout ID. Public synchronous/asynchronous
  Error cases are separate. The two existing synchronous names are preserved;
  the one existing asynchronous rename is explicit and has no guarded-census
  entry to change. Targets, outcomes and Error/provenance checks are preserved.
- Complete canonical readiness questions and all 34 Markdown files passed
  link/anchor, table, fence and whitespace checks, including untracked records.
  The 34-file/21-directory/11-relationship manifest, 19 annotation entries,
  individual acceptance fields and 42 pinned Standards paths passed validation.
- The discovery guard passed before and after these documentation corrections:
  rust=544, affected_rust=164, doctests=62, python=18, affected_python=18.
  These are existing test-discovery results, not runs against the future API.
- All five NI-D06 package hashes, approved consumer content, source/tests/examples,
  dependencies, the guarded census and unrelated working-tree files remain
  unchanged. Only the five existing delivery records named in the Work Package
  were edited. No new repository artifact, executable task or staged content
  was created. Tracked diff and untracked-file checks passed separately.

At that correction check the candidate was ready and NI-D07 was pending. The
subsequent separate user “approved” now approves that exact candidate. The
blueprint/API and NI-D06 approval are unchanged. At that transition NI-D08 was
pending; its later approval now supplies source execution permission.
At that correction checkpoint implementation had not been authorized/performed.
NI-D08 subsequently authorized it and actual source work/review is complete.
Human component acceptance is now recorded; qualification and publication remain separate.

### NI-D07 approval and task-generation transition

2026-10-23: the user replied “approved” after the corrected candidate was
presented as ready for NI-D07. Work Package section 7 records the exact approved
manifest/readiness hashes. Approval includes the named NI-F17 exception and
allows task generation only. Both original subjects were verified before mirror
updates; no implementation procedure, case, target, file operation, dependency or
public contract changed while recording approval.

At that approval transition the Source-layout Manifest used approved/active;
its current accepted/active state follows actual source comparison and user
component acceptance. The checklist above
records approval before task generation. [07 task matrix](07-task-matrix.md)
contains seven tasks. At that task-generation check source execution was still
blocked and source/configuration were unchanged. The later NI-D08 approval now
authorizes the actual source/test/example/documentation/package work. Source
review, owner component acceptance, actual qualification and closure retain their
separate records and gates. No earlier readiness/check result is relabeled as
implementation evidence.

### NI-D08 implementation transition

NI-D08 is resolved/approved following the user's explicit “approved” to the
source-implementation request. NI-TASK01–04 may execute under the exact approved
plan. Current actual results and Layout comparison belong to the component and
task/review owners; earlier readiness evidence remains preparation evidence.
No component acceptance, qualification or publication follows from permission.
