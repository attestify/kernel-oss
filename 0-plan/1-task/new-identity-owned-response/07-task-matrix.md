# New Identity ordered task matrix

This is the authoritative generated matrix referenced by Work Package section 8.
It orders execution; the component manifest owns exact source paths, and actual
review, acceptance, qualification and closure retain their respective decisions.
Generated 2026-10-23 **after** NI-D06 blueprint approval and the user's subsequent
NI-D07 approval of corrected source readiness/layout and the NI-F17 example
exception. [NI-D07](00-work-package.md#ni-d07--exact-final-layoutreadiness-approval-subject)
identifies the exact approved inputs; [06](06-source-implementation-readiness.md)
retains their procedure and correction evidence. Standards baseline is
f0b884af3e3a68218c8dafaddd8a244eba6532bf; unselected working variants do not apply.

NI-D08 now authorizes implementation/source verification of NI-TASK01–04.
NI-TASK01–04 are complete/realized for source implementation/review; NI-TASK05
is complete/realized after human component acceptance. NI-TASK06 procedures
passed and were accepted by the user. NI-TASK07 completed final reconciliation
and the user-authorized bounded closure. All seven tasks are complete/realized. Empty
Disposition cells mean no final treatment has been selected, not an
invented pending disposition. Task status/disposition belongs only to this matrix.

All source changes are in the root kernel_oss Cargo project, Rust edition 2024,
within this repository. Record-only tasks use delivery-relative paths below.
The independently governed component is NI-GW; no per-file component or parent
wrapper task is created. Every Parent cell is none because these are direct
Work Package tasks, not subtasks of an invented task.

## Governing references and record owners

| Reference | Exact committed source | Applied sections |
| --- | --- | --- |
| S29 | [1-standards/29-component-delivery-and-task-decomposition.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/29-component-delivery-and-task-decomposition.md) | Delivery lifecycle; Task decomposition/fields; record independence; closure |
| LAYOUT | [5-templates/guides/component-delivery-source-layout-guide.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/guides/component-delivery-source-layout-guide.md) | Exact file/module recipes and grouped realization |
| R23 | [7-specifications/rust/23-rust-module-organization.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/23-rust-module-organization.md) | Directory/leaf/object homes, exports, internal/test support and companions |
| R06 | [7-specifications/rust/06-testing.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/7-specifications/rust/06-testing.md) | Ordinary interfaces, result/provenance assertions, naming and test sizes |
| S28 | [1-standards/28-source-realization-traceability.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/1-standards/28-source-realization-traceability.md) | Source/test annotations and authoritative target review |
| REVIEW | [5-templates/component-delivery-component-source-realization-review-template.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/component-delivery-component-source-realization-review-template.md) | Complete Implementation Review, triad, findings and target assessment |
| TRACE | [5-templates/source-realization-traceability-review-checklist.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/source-realization-traceability-review-checklist.md) | Detailed actual annotation/source/test review |
| ACCEPT | [5-templates/component-delivery-component-acceptance-record-template.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/component-delivery-component-acceptance-record-template.md) | Separate artifact/target results and owner decision |
| CLOSE | [5-templates/component-delivery-closure-and-verification-checklist.md](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/component-delivery-closure-and-verification-checklist.md) | Complete reconciliation and independence checks |

Behavior is kernel-new-identity-gw@0.1.0 and its approved consumer contract;
[03 package manifest](03-blueprint-package.md) owns five-file identities and
comparison. [NI-GW manifest](components/NI-GW/source-layout-manifest.md) owns
34 file IDs, 21 directory IDs and 11 module relationships. [NI-GW checklist](components/NI-GW/implementation-checklist.md)
owns individual source/test inventory, including the 28 named cases in 06.
[NI-GW acceptance](components/NI-GW/acceptance-record.md) owns the separate
artifact/target results. These records are linked, not copied into a second
editable task-specific manifest or acceptance ledger.

## Retained prerequisites — no changed implementation tasks

| Layout ID | Repository/source-project-relative path | Retained obligation |
| --- | --- | --- |
| NI-F06 | src/gateway/identity/mod.rs | Deprecated IdentityGateway signature/behavior; no executable or deprecation change |
| NI-F07 | src/gateway/identity/tests.rs | Existing legacy tests unchanged |
| NI-F25 | Cargo.lock | Existing resolution and 0.6.0 root version unchanged |
| NI-F26 | src/gateway/mod.rs | Shared roles and existing public capability declaration unchanged |
| NI-F27 | src/response/mod.rs | Existing boxed Send ResponseFuture unchanged |
| NI-F28 | src/ulid/mod.rs | Existing ULID identity/nil/formatting behavior unchanged |
| NI-F29 | src/error/mod.rs | Existing bounded Error/provenance/kinds unchanged |

Inspect these as prerequisites and verify preservation under NI-TASK04; do not
manufacture source edit tasks for them. No runtime/dev dependency, version bump,
tag, release, proprietary/Application/Identity source or Standards edit is selected.

## Ordered tasks

Target cells identify contributions or review scope; actual target conclusions
remain owned by the canonical source review, not the task completion fields. Direct source annotations use only their own actual claims. Grouped
source rows join each listed file's separate acceptance entry below; a group
completion flag cannot accept its constituents. The core row is deliberately
atomic for verification, as required by corrected NI-D07-R01.

| Task ID | Parent | Artifact | Classification | Layer | Owner | Blueprint/spec ID/version | Target IDs/kind | Source-layout IDs/paths | Standard reference | Template section | Operation | Dependencies | Acceptance record | Status | Disposition | Decision ref | Residual follow-up |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-TASK01 | none | Core capability/Response, unit tests and shared fixture subtree | Gateway / parent-owned Response and verification | Kernel foundation | Kernel OSS implementation owner (Codex under explicit user authorization) | kernel-new-identity-gw@0.1.0; no separate specification | NI-T01–NI-T16; path/invariant contributions by artifact; preservation review remains NI-TASK04 | NI-F01, NI-F02, NI-F03, NI-F04, NI-F05, NI-F30, NI-F31, NI-F32, NI-F33, NI-F34 | S29; LAYOUT; R23; R06; S28 | 06 Implementation plan; manifest File/Test-companion/Module relationships | Modify/create the complete core batch, annotations and 23 library-case declarations; wire every module/export/fixture/companion before verification; apply the exact asynchronous rename | NI-D06 and NI-D07 effective; retained NI-F25–NI-F29 available; NI-D08 effective | NI-GW acceptance: individual NI-F01–05 and NI-F30–34 entries; actual manifest comparison and named core results | complete | realized | NI-D07 approved; NI-D08 approved | NI-D08 effective; discrepancies return to their governing owner |
| NI-TASK02 | none | Public consumers and offline compiler controls | Source verification | Kernel public consumer boundary | Kernel OSS implementation owner | kernel-new-identity-gw@0.1.0 | NI-T01/02/03/07/08/09/10/11/13/15/16; path/invariant | NI-F08, NI-F09, NI-F10, NI-F11, NI-F12, NI-F13, NI-F14, NI-F15, NI-F16 | S29; R23; R06; S28 | 06 Individual test cases / Compiler controls; manifest File/Module relationships | Create real-library consumer/harness/fixtures; five separately named public cases plus reused companions; positive silent binary before six intended compiler rejections; isolated output cleanup | NI-TASK01; NI-D08 | NI-GW acceptance: separate NI-F08–NI-F16 results; expected diagnostic/output and actual source identity | complete | realized | NI-D07 approved; NI-D08 approved | No substitution proves production Driver/native behavior |
| NI-TASK03 | none | Existing example, consumer/navigation/testing docs, changelog and package inclusion | Source example / consumer documentation / package configuration | Kernel consumer/documentation boundary | Kernel OSS implementation owner | kernel-new-identity-gw@0.1.0 | NI-T01–NI-T18; documentation/preservation contributions; NI-F17 only NI-T07/15 | NI-F17, NI-F18, NI-F19, NI-F20, NI-F21, NI-F22, NI-F23, NI-F24 | S29; R23; R06; S28; local README/doc convention | 06 Precise documentation/packaging edits; 03 package comparison | Modify exactly the manifested paths; migrate and run the example under the named exception; keep unreleased/0.6.0 distinction; include TOML/SVG; no version/dependency changes | NI-TASK01 and NI-TASK02; NI-D08 | NI-GW acceptance: individual NI-F17–NI-F24 results; 03 package comparison; source/doc/example/package outputs | complete | realized | NI-D07 approved including NI-F17 exception; NI-D08 approved | A material contract change needs owner review; do not silently rewrite NI-D06 approval identity |
| NI-TASK04 | none | Full source validation, actual comparison and canonical Implementation Review | Implementation Review / source verification | Kernel component review | Kernel OSS reviewer (agent review, not independent human approval) | kernel-new-identity-gw@0.1.0 | NI-T01–NI-T18; every path/invariant; actual annotation/source relationships | All 34 file IDs, NI-DIR01–21, NI-M01–11; record-only writes at components/NI-GW/source-realization-review.md and 08-source-realization-review.md | S29; REVIEW; TRACE; R23; R06; S28 | Complete REVIEW template and TRACE checklist; manifest actual comparison; 06 validation plan | Run targeted/full required checks on exact candidate; inspect every target and retained prerequisite; populate one component review and the link-only 08 index; fix/reverify direct source defects within authorized scope | NI-TASK01, NI-TASK02 and NI-TASK03; NI-D08 | Canonical component review triad/findings/18 target assessments; manifest per-path/annotation results; exact command outputs/limits; no component acceptance inferred | complete | realized | NI-D07 approved; NI-D08 approved; material governing deviations need their own decision | Unresolved required finding prevents accepted review/component acceptance; qualified external claims remain excluded |
| NI-TASK05 | none | Bounded NI-GW component acceptance | Component acceptance | Kernel owner acceptance | User in Kernel component-owner capacity; Codex prepares evidence | kernel-new-identity-gw@0.1.0 | NI-T01–NI-T18; every individually reviewed obligation | Reviewed scope NI-F01–34 / NI-DIR01–21 / NI-M01–11; update existing components/NI-GW/acceptance-record.md and status mirrors | S29; ACCEPT | Acceptance identity, individual entries, required links and decision | Present exact source/review/layout results; record actual owner acceptance or bounded residual disposition only when given; reconcile component/Work Package mirrors | NI-TASK04 and its required findings resolved; actual explicit component-owner acceptance | Existing NI-GW acceptance decision with exact source scope, date and authority; no duplicate acceptance per task | complete | realized | Actual user acceptance at NI-GW acceptance-record.md#acceptance-decision | Cannot mark complete by tests or a recommendation; no acceptance assumed for a changed candidate |
| NI-TASK06 | none | Scoped external Rust-consumer qualification | Qualification artifact | Kernel public-library composed boundary | Kernel OSS qualifier; user for required qualification acceptance | kernel-new-identity-gw@0.1.0; 09 selected method | NI-Q01/02/03 method cases mapped to NI-T01/02/03/07/10/11/13/14/15/18 | Record-only update 09-qualification.md; execute actual NI-F17/NI-F10 against accepted source | S29; selected 09 method; consumer documentation shared review | 09 Method/cases, Execution/results, Qualification acceptance | Run the example and separate positive/error public binary independently from source-test runs; inspect package/availability and preservation; retain actual exit/output/source/environment identities and required acceptance | NI-TASK05 accepted component; actual method prerequisites available | 09 individual NI-Q01, NI-Q02 and NI-Q03 results and required accepting-owner disposition, separate from source-test evidence | complete | realized | Actual user NI-Q01/02/03 acceptance at 09#qualification-acceptance | No production issuance, facade, Application, protocol or release qualification inferred |
| NI-TASK07 | none | Closure reconciliation and dependency handoff scope | Delivery closure | Kernel delivery owner | Kernel OSS delivery owner; user for required closure/follow-up decisions | kernel-new-identity-gw@0.1.0 | All 18 targets; all tasks/components/layouts/findings and selected qualification cases | Create populated 10-closure.md; update 00 Work Package and existing source/layout/component/task mirrors only | S29; CLOSE | Complete Closure and Verification Checklist; W sections 13/14 | Reconcile every obligation and independence check; verify maintained docs/source/tests without delivery-directory reliance; select only an evidenced closure outcome; prepare exact state/limitations for coordinating human, without sending messages | NI-TASK04 accepted review, NI-TASK05 owner acceptance, NI-TASK06 actual qualification and any required acceptance | 10 authoritative closure/checklist and actual independence outputs; current residual owner/condition; Work Package read-only outcome mirror | complete | realized | Actual user bounded closure authorization and complete checklist at 10#closure-authority-and-final-reconciliation | NI-R03 release/downstream work remains separately owned; no commit/tag/publication authorized |

## Execution and individual acceptance joins

- NI-TASK01 covers exactly ten core file entries, the relevant new directories,
  NI-M02–NI-M06 and NI-M08–NI-M11. NI-M01 is retained existing exposure.
  Its 23 named library cases are listed in 06; shared companion source is also
  compiled later under the external consumer. Discover each expected case before
  accepting its execution; zero selected tests are missing evidence.
- NI-TASK02 covers nine distinct file entries and NI-M07 external reuse. The
  five public named cases and four reused companion cases are observed in their
  actual integration harness. Record each fixture's positive/negative result,
  not only the compiler harness's aggregate success.
- NI-TASK03 covers eight distinct file entries and separately checks each
  consumer/navigation/testing/changelog/package effect. NI-PKG01–05 comparison
  remains in 03; approved design is not expanded into a second implementation.
- The seven retained file entries have no implementation row. NI-TASK04 checks
  each one's unchanged state and required behavior, alongside every changed path.
- NI-TASK04 assesses all 18 targets individually using actual source, meaningful
  assertions, applicable language rules and inspected outputs. A Source Review
  result cannot substitute for the separate NI-TASK05 acceptance decision.
- NI-TASK06 owns three qualification results under the existing 09 method. Source
  tests are inputs, never replacement qualification executions.
- NI-TASK07 uses the official complete checklist. It cannot select fully complete
  while an applicable target, acceptance, finding, qualification or independence
  obligation remains unresolved. Approved follow-up needs its real owner and
  schedule or explicit condition in Work Package section 14.

No final disposition, source-test result, review triad, component acceptance,
qualification outcome or closure determination is fabricated here. Later status
changes reconcile this matrix and its linked record owners in the same transition.

## Current execution boundary

NI-D07 authorizes this task generation. [NI-D08](00-work-package.md#ni-d08--implementation-authorization-subject)
now authorizes implementation and source-verification execution of NI-TASK01–04 under
the approved scope. It does not approve the results or human decisions in
NI-TASK05–07. Previously authorized record preparation may continue; source,
consumer documentation implementation, compiler fixtures and package edits are now authorized under NI-D08. No new release/version or external repository work is included.

## Generation validation

2026-10-23 generation checks passed: seven complete 18-field rows with acyclic
predecessors; exact allocation of all 27 changed file IDs to NI-TASK01–03 and
seven retained prerequisites; all 34 individual acceptance joins; 28 named cases
and the corrected core batch preserved. Every current execution status is blocked
or planned, with no final disposition or accepted result. NI-D07 is effective;
NI-D08 remains open/pending.

All 35 Markdown files, including the new untracked matrix, passed local links/
anchors, tables, fences and whitespace checks. The complete readiness form,
34-file/21-directory/11-module manifest, 19 annotation entries, 18 targets and
42 commit-pinned Standards paths passed integrity checks. All five approved
blueprint hashes are unchanged. Reversing only the recorded lifecycle mirrors
reproduced both exact NI-D07 approved input hashes; no approved plan change is
hidden in the transition.

Preservation checks found only nine existing delivery records modified and this
one populated record created. Source, tests, examples, tools, dependency files,
the guarded census, product documentation and unrelated working changes are
byte-identical to the pre-transition state. Git index is unchanged and
`git diff --check` passed; untracked files were checked separately. No Kernel
compiler/test or qualification run was repeated for these record-only changes.
No task has executed and implementation has not begun.

Execution transition: NI-D08 approved after this matrix was generated and reviewed.
The Generation validation section records pre-execution checks only; its earlier
blocked/planned statements are not current execution statuses. Current rows own
status and final disposition. No approval/acceptance outcome is supplied by them.

Core checkpoint: NI-TASK01's ten manifested files are implemented with their
module wiring, ordinary-interface companions and planned annotations. Actual
discovery found all 23 expected library cases, then all 23 passed under the
locked offline test command. This completes the bounded implementation task,
not component acceptance or the later full Implementation Review. NI-TASK02
now executes against those real public exports.

Public/compiler checkpoint: NI-TASK02's nine files are implemented. The public
harness passed all nine tests (five public cases plus four shared companions).
The positive separate-crate binary compiled and executed silently; each of six
negatives was rejected for its exact intended code/obligation. No dependency or
root lock changed. These source results do not establish composed qualification.
NI-TASK03 now migrates the example and exact documentation/package surfaces.

Documentation/example checkpoint: NI-TASK03's eight manifested paths are
updated. The checked example ran successfully; package listing includes all five
contract/blueprint/diagram paths and excludes delivery records. Reversing only
the three planned guide presentation/example edits reproduces the exact NI-D06
approved guide, so no behavioral amendment is hidden in the doc update. Version
0.6.0 and Cargo.lock/dependencies are unchanged. NI-TASK04 now performs full
validation and direct source/target review before owner component acceptance.

Source-review correction NI-IR01: the initial raw-ULID fixture checked only the
old caller return shape. NI-TASK04 identified the consumer contract's explicit
old-implementation binding obligation and reopens NI-TASK02 for the bounded
NI-F09/NI-F14 correction (since verified in the final checkpoint below). The same fixture now also requires the incompatible
associated Response binding generically, avoiding a new named type/file and
orphan-rule artifacts. The original E0308 check remains; E0271 additionally
proves the implementation-bound mismatch. At that correction checkpoint reverification was required; it is now complete. No API,
file layout, dependency, behavior or blueprint target changes.

Final source-review checkpoint, 2026-10-23: NI-IR01's bounded same-file test
correction is verified; NI-TASK02 is complete/realized again. NI-TASK04 completed
the actual 34-file/21-directory/11-module comparison, all 18 target assessments,
the complete canonical Implementation Review and final required checks on the
corrected source. Its result/evidence is owned by the component review and
verification.json. NI-TASK01–04 are complete/realized for implementation/source
review only. At that source-review checkpoint NI-TASK05 awaited actual user component
acceptance and NI-TASK06/07 had not run. The subsequent acceptance is now
recorded at its owner; current rows identify execution state. At that checkpoint no acceptance, qualification, closure, release, version
selection or publication was inferred; subsequent actual acceptance and
qualification results are now recorded at their owners.
