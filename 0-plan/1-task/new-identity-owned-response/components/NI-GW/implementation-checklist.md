# NI-GW Component Implementation Checklist

## Component identity and governance

```text
component_id: NI-GW
component_name: Kernel New Identity Gateway and parent-owned Response
component_classification: gateway
usecase_classification: not applicable
handler_input_mode: not applicable
parent_usecase_blueprint_id: not applicable
handler_blueprint_id: not applicable
event_value_blueprint_id: not applicable
architectural_owner: Independently governed Attestify Kernel OSS
parent_component_or_blueprint: none; existing shared capability
governing_blueprint_id: kernel-new-identity-gw
governing_blueprint_version: 0.1.0
implementation_specification_id: not required; rationale and readiness-stage assessment in 06
implementation_specification_version: not applicable
source_project: kernel-oss (root Cargo project)
source_role: Kernel shared Gateway / parent-owned support
target_namespace: NI-T01 through NI-T18
source_layout_manifest: source-layout-manifest.md (approved at NI-D07)
blueprint_package_manifest: ../../03-blueprint-package.md
language_module_specification: Rust23 at committed baseline f0b884af3e3a68218c8dafaddd8a244eba6532bf
```

One component shares the same owner, lifecycle, readiness and review boundary.
Response and builder remain parent-owned support; tests are verification within
this component. No per-file component or production Driver is created. Consumer contract and complete corrected blueprint package are approved at NI-D06. Layout/readiness
approval is effective at NI-D07. Source execution is authorized under NI-D08.

## Planned component obligations

### Dependencies and boundaries

| Dependency | Required condition | Owner | Readiness impact |
| --- | --- | --- | --- |
| ULID, Error/provenance, shared roles/future | Preserve current public identities and behavior | Kernel OSS | Existing retained foundations; no change tasks |
| Consumer contract revision 0.1.0 | Exact semantics unchanged; approved presentation/example updates only | Kernel contract owner | Approved behavior; current hash in Work Package |
| Approved blueprint package | Five exact reviewed file hashes | Kernel owner | NI-D06 effective; no material change |
| Facade/framework/Identity | Actual independently owned migration and graph verification | Receiving owners | Coordination/handoff required; no claim that OSS tests qualify them |

### Component boundary summary

Public capability: existing `gateway::new_identity` with two marker names and the
approved Response/builder. Source project: root kernel_oss. Parent/re-export/test
relationships and every path are owned by [the finalized manifest](source-layout-manifest.md),
not duplicated here. One unversioned declaration leaf and one executable Response
home are implemented and reviewed; no runtime generation implementation.

### Authoritative source-layout manifest

[source-layout-manifest.md](source-layout-manifest.md) is the single owner of
all planned directories/files, family applicability, annotations, companions,
module wiring, dependencies and later actual comparison. NI-D07 approved the final plan after NI-D06. The manifest grants no permission;
[07 task matrix](../../07-task-matrix.md) owns execution rows and NI-D08 explicitly authorized source work.

### Contract and implementation obligations

- [x] Public surface, parent ownership, state and immutability defined.
- [x] Exact Kernel construction errors and preservation/Debug obligations defined.
- [x] Public documentation, example, packaging and migration obligations inventoried.
- [x] Application/I/O/Driver boundaries and qualification limits explicit.
- [x] Usecase orchestration, Handler/event and concrete resource lifecycle are not applicable.
- [x] No new dependency or additional target namespace required by current source scope.

### Logical-path and invariant inventory

| Target ID | Target kind | Condition/claim | Expected result/evidence | Planned source artifact | Planned test or review disposition |
| --- | --- | --- | --- | --- | --- |
| NI-T01 | path | Empty builder rejects with exact missing error and absent provenance | Empty finalization test | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T02 | path | Nil candidate rejects with exact nil error and absent provenance | Nil finalization test | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T03 | path | Any nonzero candidate is stored unchanged, including numeric minimum/maximum and zero timestamp | Independent boundary vectors | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T04 | path | Last setter replaces pending input; finalization validates only that candidate | Nil-to-valid and valid-to-nil cases | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T05 | path | Builder clones preserve pending state and finalize independently | Empty/nil/valid builder clone cases | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T06 | path | Response cloning preserves value equality; unequal identities remain unequal | Equal/different finalized values | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T07 | path | Synchronous no-input marker invocation returns the finalized Response | External concrete implementation and trait object | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T08 | path | Asynchronous no-input marker invocation completes with the same Response contract | External concrete implementation and Send future | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T09 | path | Existing Driver Error is preserved, including provenance, in both execution models | Pass-through consumer cases using real Error | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T10 | invariant | Response owns one non-nil Value with immutable access and no public construction bypass | Public negative compiler checks and source review | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T11 | invariant | Supported traits and exact redacted Debug have no identity leakage in any builder state | Trait checks, formatting assertions and prohibited trait checks | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T12 | invariant | Construction has no generation, parsing, clock, entropy, persistence or sequence effects | Source review; no simulated measurement proves absence | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T13 | invariant | Existing canonical ULID, Error, Gateway roles and future are reused without new dependencies | Public identity/build/dependency inspection | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T14 | invariant | Legacy identity behavior and unrelated exported APIs are preserved | Legacy suites and exact scoped source comparison | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T15 | invariant | Breaking migration is explicit; no duplicate modern seam or automatic adapter | Consumer documentation and compiler rejection of old binding | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T16 | invariant | A copied accessor value cannot mutate finalized Response; shared use has no mutable API | Borrow/copy use, Send/Sync checks and source review | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T17 | invariant | Documentation preserves pre-lock clock validation and synchronized candidate/finalize/commit, without claiming a Kernel Driver implementation | Document fidelity review only; actual Driver/concurrency/commit evidence is external | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |
| NI-T18 | invariant | Availability, qualification and receipt limits are truthful; wrapper success is not issuance-history or delivery proof | Contract/documentation review; no product/release claim | See manifest file target joins | Test inventory below; NI-T12/17/18 include source/document review |


Every target maps to concrete planned files in the manifest. NI-T17 is review-only
document fidelity; actual Driver sequence behavior stays outside this component.
NI-T12 is assessed through production-source inspection of NI-F03, not an
ordinary-interface unit-test annotation. Actual target conclusions are owned by the linked Implementation Review, not this inventory.

### Planned test inventory

| Test ID | Layout ID | Core path/invariant/outcome | Governing targets | Planned source module/function scope | Test size | Fixture/expected contract |
| --- | --- | --- | --- | --- | --- | --- |
| NI-TEST01 | NI-F05 | constructor entry points; missing/nil exact errors | NI-T01/02 | Response ordinary-interface tests | SM | Assert complete audience/kind/message/provenance |
| NI-TEST02 | NI-F05 | nonzero min/max/zero timestamp; last setter and clone | NI-T03–NI-T06 | Response ordinary-interface tests | SM | Independent fixed ULID vectors; no stringify/reparse |
| NI-TEST03 | NI-F05 | traits, Debug, borrowed/copied access | NI-T10/11/16 | Response ordinary-interface tests | SM | Absent/nil/valid pending states; distinct Values |
| NI-TEST04 | NI-F04, NI-F30–NI-F34 | sync and async success/errors | NI-T07–NI-T09 | All three existing behaviors retained; two synchronous names unchanged; exact asynchronous rename and new named cases in 06 | SM | Real Error/provenance and finalized Response; core tests run only after the complete core batch is wired |
| NI-TEST05 | NI-F08, NI-F30–NI-F34 | external coercions and direct shared types | NI-T07–NI-T09/11/13/16 | Public integration tests; distinct synchronous and asynchronous Error cases in 06 | SM | True external consumer of real library, after the shared fixture subtree exists |
| NI-TEST06 | NI-F09–NI-F16 | positive fixture assertions followed by intended compiler failures | NI-T01, NI-T02, NI-T03, NI-T10, NI-T11, NI-T13, NI-T15, NI-T16 | Bounded compiler suite; fixture-level direct claims remain in the manifest | MD | Offline actual path dependency; generated target directory cleaned |
| NI-TEST07 | NI-F07 | legacy behavior preservation | NI-T14 | Existing unchanged legacy tests | SM | Existing expected nil/success/error behavior |
| NI-TEST08 | NI-F17 | checked example build and separate qualification run | NI-T07/15 | Existing deterministic composition example | SM | Preserve user/email/exact identity assertions |
| NI-TEST09 | NI-F32 | Synchronous reused fixture preserves configured success/Error through ordinary calls | NI-T07, NI-T09 | Static fixture companion; no private fields | SM | Same configured typed outcome on repeated calls |
| NI-TEST10 | NI-F34 | Asynchronous reused fixture completes with the configured success/Error | NI-T08, NI-T09 | Async fixture companion; no runtime/worker promise | SM | Owned ready Send future; complete Error/provenance unchanged |

## Implementation readiness gate

Prepared in [06 readiness](../../06-source-implementation-readiness.md), after
NI-D06 blueprint approval. Applicable specification treatment, plan, tests and
manifest are assessed there. NI-D07 approved the corrected exact scope and
example exception before seven tasks were generated in 07. NI-D08 now authorizes source
execution of tasks 01–04, now complete for source implementation/review.
Component status is complete with realized disposition; actual owner acceptance is recorded separately.

## Actual realization record

### Actual source artifacts and annotations

Core batch NI-F01–05/30–34 is implemented, including its public exports,
private Response state, test-only fixture homes and source/test annotations.
All 23 expected library cases and nine external cases were discovered and passed.
Public compiler controls, example/documentation/package work, complete artifact
comparison, actual annotation inventory and full source review are complete under
NI-TASK04. Full evidence resolves through the canonical review and verification.json.
Existing bare-ULID source remains historical baseline evidence only.

### Actual source-layout comparison

[The manifest's actual comparison](source-layout-manifest.md#planned-to-actual-comparison)
is complete for every file/directory/module entry. It is the sole comparison
owner; no duplicate path verdict is created here.

### Actual orchestration realization, when applicable

Not applicable: no Orchestration Usecase or child composition in this component.

### Actual source tests and mappings

[The actual source-test annotation review](source-realization-review.md#source-test-annotation-review)
owns the exact function/artifact inventory and evidence. Planned inventory above
remains the grouping index; it is not relabeled as actual execution evidence.

### Source-test annotation review

[Actual detailed annotation review](source-realization-review.md#source-test-annotation-review)
assesses all 29 unique test functions and seven compiler fixture artifacts
against the exact selected checklist. This is the actual test-to-layout index:
NI-F04 (5 functions), NI-F05 (14), NI-F08 (5), NI-F32 (2), NI-F34 (2), NI-F09
(1 MD suite), NI-F10–NI-F16 (seven compiler fixture files). The four shared
companion functions execute in both library and integration crates; they are
one maintained source set. Every source annotation remains attached at its owner.

### Target disposition

[Canonical review](source-realization-review.md#target-implementation-review)
owns each of NI-T01–NI-T18 and the exact source/evidence/rationale/target fields.
This checklist links those assessments without a second editable target verdict.

## Component review and acceptance links

- [Implementation Review](source-realization-review.md): actual direct source,
  tests, annotations and layout assessment; [exact inputs/output](verification.json).
- [Source layout actual comparison](source-layout-manifest.md#planned-to-actual-comparison):
  all 34 files, 21 directories, 11 module joins and 19 annotation entries inspected.
- [Acceptance record](acceptance-record.md): each artifact and target's source
  evidence populated; human component acceptance recorded.
- [Qualification method](../../09-qualification.md): all three selected cases separately executed, passed and accepted by the user.
  Prior source runs do not supply those results or that acceptance.
- Residual release/downstream obligations: Work Package section 14, separately owned.

## Component status

- [ ] planned
- [ ] ready
- [ ] in-progress
- [ ] in-review
- [ ] blocked
- [x] complete
- [ ] stale-reference

Final disposition: `realized`; actual source/review evidence and human component acceptance are recorded. Qualification acceptance and bounded closure are separately recorded at 09 and 10.
This record owns component status, not blueprint approval or delivery closure.
