# Kernel New Identity Gateway

**Availability — revised Error profile, unreleased source.** This revision 0.2.0
specifies System/InvalidInput for missing or nil NewIdentity construction. The
local Kernel 0.8.0 candidate implements that mapping. Released Kernel 0.7.0
implements blueprint 0.1.0 and retains System/ProcessingFailure. The local 0.8.0
implementation is not a release or a downstream adoption claim.

[Blueprint metadata: `blueprint.toml`](./blueprint.toml)

## Purpose

Evolve the independently governed Attestify Kernel OSS New Identity capability
so one no-input invocation returns a parent-owned finalized Response containing
one non-nil existing Kernel ULID, or the existing Kernel Error. Both synchronous
and asynchronous forms express the same capability. This blueprint's revision
0.2.0 identifies this document independently of the crate version. The owned
Response API is introduced in Kernel OSS 0.7.0; the 0.6.0 markers return bare ULID.

## Scope

### In scope

The shared seam, its owned Response and construction contract, immutable access,
exact safe diagnostics, caller-visible failure propagation and compatibility
limits. Response and builder are support objects of this Gateway, not standalone
Value or Entity contracts.

### Out of scope

Identity generation algorithms, clocks, entropy, process-local sequence storage,
production Drivers, Application registration, protocols, facades, transport
mappings, product adoption and release publication. No additional Gateway, ULID,
Error, request, universal Response base or implicit adapter is introduced.

## Participants and boundaries

| Participant | Owned responsibility |
| --- | --- |
| Independently governed Attestify Kernel OSS | Own this shared Gateway, Response, construction and bounded errors |
| Consumer | Select and invoke implementation; use the verified identity; own any additional business invariant |
| Concrete Driver (external to this component) | Supply candidate or bounded Error; fulfill its own generation/state contract |
| Response finalization | Collect candidate, enforce presence/non-nil and publish immutable exact payload |
| Downstream facade/framework owner | Verify exact re-export/dependency identities and actual invocation compatibility |

Ownership is expressly Attestify Kernel OSS, not a Domain-local or shared-Domain
Gateway. Domain reuse-count/promotion and named parent-Usecase requirements do
not apply. A consumer or Driver is not manufactured to justify this existing
foundational ownership. There is no parent Usecase blueprint in this package.

## Behavioral flow

1. Invoke the no-input Gateway once through the selected execution model.
2. The concrete implementation fulfills its own bounded capability. A failure
   propagates its existing Kernel Error, including optional Classification.
3. For success, collect one already typed ULID; replacing pending input selects
   the latest supplied candidate without validation or generation.
4. Finalization checks presence, then non-nil, and exposes the exact candidate in
   an immutable owned Response. Failure returns no finalized object.
5. Return that Response, or complete the asynchronous invocation with it.

Response construction may also be used independently; its missing/nil failures
are construction paths, not hypothetical invalid caller Requests.

## Prospective Error mapping amendment

For the revised [Error consumer contract](../../error/README.md#availability-and-effectivity),
the selected replacements for NI-P01 and NI-P02 are:

| Path ID | Trigger | Ordered behavior | Revised complete error | Final result/state | Targets |
| --- | --- | --- | --- | --- | --- |
| NI-P01 | Builder has no identity candidate | Check presence once before non-nil; no external call | System/InvalidInput; exactly `A new identity response requires an identity.`; Classification absent | No finalized Response, generation, I/O or external state change | NI-T01 |
| NI-P02 | Builder has supplied nil candidate | Check presence then nil once; no external call | System/InvalidInput; exactly `A new identity response cannot contain a nil identity.`; Classification absent | No finalized Response, generation, I/O or external state change | NI-T02 |

These are correct candidate rejections, not proven broken finalized-state
invariants. NI-P03–NI-P09 and NI-T03 onward retain their stated success,
replacement, clone, redaction, concurrency and unchanged Driver-Error obligations.
NI-T01/NI-T02 retain target identity; their governing revised tuples above need
fresh actual source/test evidence. No old ProcessingFailure result is re-labelled
as InvalidInput evidence. Source and tests that realize these revised target
meanings identify kernel-new-identity-gw@0.2.0 and their direct targets; changing
a reference alone supplies no realization or passing-test evidence.

The following logical-path table is normative for blueprint0.2.0. The released
blueprint0.1.0 remains available at its immutable Kernel0.7.0 tag; its older error
categories are not alternative implementation instructions for this revision.

## Logical paths

| Path ID | Initial state and trigger | Input or decision | Ordered calls and maximum count | Expected result or error | Error contract | Finalized result or error outcome | State change | Verification target IDs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-P01 | No candidate; finalize | Missing value | Check presence once; no external call | Missing-identity Error | System; InvalidInput; exact: A new identity response requires an identity. | No Response | No external state change | NI-T01 |
| NI-P02 | Nil candidate; finalize | Zero Value | Presence then nil check once; no external call | Nil-identity Error | System; InvalidInput; exact: A new identity response cannot contain a nil identity. | No Response | No external state change | NI-T02 |
| NI-P03 | Nonzero candidate; finalize | Already verified Kernel ULID | Presence then non-nil check; preserve exact value | Finalized owned Response | N/A | Immutable non-nil payload | No external state change | NI-T03 |
| NI-P04 | Builder has candidate; replace then finalize | Last selected Value | Each setter replaces; finalization observes last candidate | NI-P02 or NI-P03 according to last Value | Same exact error as selected path, if nil | Response or bounded error | Earlier candidate discarded; no generation | NI-T04 |
| NI-P05 | Builder cloned; finalize original/copy | Absent, nil or valid pending state | Each copy finalizes independently | Corresponding NI-P01/02/03 outcome | Same selected path error; no Error clone retained | Each copy obeys finalization | No external state change | NI-T05 |
| NI-P06 | Finalized Response cloned/compared/read | Same/different Value and copied access | Clone/read/compare; no external call | Equal clones; unequal different identities; original unchanged | N/A | Valid owned Responses | No mutation through access | NI-T06, NI-T16 |
| NI-P07 | Synchronous no-input invocation | Concrete implementation success | One execute invocation; finalize before return | Finalized owned Response | N/A | Caller receives verified payload | Concrete-owned; wrapper adds none | NI-T07 |
| NI-P08 | Asynchronous no-input invocation | Concrete implementation success | One execute invocation; completion returns finalized payload | Finalized owned Response | N/A | Caller receives verified payload | Concrete-owned; no added background task | NI-T08 |
| NI-P09 | Concrete implementation fails | Existing bounded Error | One invocation; propagate Error without wrapper replacement | Same Kernel Error | Kind, Audience, message and optional Classification unchanged from provided Error | No successful Response | Concrete-owned failure contract; wrapper adds none | NI-T09 |

The wrapper makes zero external calls. One execution-model invocation does not
specify how many clock/entropy operations an external Driver performs. Existing
Driver contracts retain that authority; this blueprint adds no retry or I/O.
The three pending-state classes are disjoint, so presence precedes nil without
competing error precedence. The clone cases partition by those same classes.

## Contract

### Execution and Request

One no-input execute operation exists in synchronous and asynchronous forms.
Successful completion returns this Gateway's Response; failure uses the existing
Kernel Error. The asynchronous form returns an explicit completion for that
invocation. The Gateway may be shared; this does not promise that a returned
completion can itself be shared or cloned. Its precise Rust bounds are defined by
the consumer contract. No request object or request builder exists because no
caller operation data crosses this seam.

### Parent-owned Response and construction

Response concept: exactly one privately owned verified Kernel ULID. Its builder
starts empty, accepts the already typed candidate by value, and replaces pending
state when set again. Construction entry points and required delegation are
specified in the [consumer contract](README.md#construction-and-use).
Finalization consumes the builder, validates presence then non-nil, and publishes
the immutable exact Value. No primitive-input, normalization, reparsing or
conversion path is provided. No alternate public constructor, default Response,
field literal, mutable accessor or unchecked conversion bypasses finalization.

The two exact construction errors are listed in the logical paths. Both are
system processing failures, begin without classification and disclose no candidate
or native diagnostics. Existing Driver errors retain their audience, kind,
message and optional Classification; their particular categories are not redefined here.

Supported cloning, equality, thread-sharing and exact redacted diagnostic
behavior are defined by [Traits and diagnostic formatting](README.md#traits-and-diagnostic-formatting).
Responses compare by their contained Value. Builder clones hold independent
pending input; each must finalize. Access borrows the stored Value immutably;
copying that Value cannot mutate the Response. General ULID nil/format semantics
are retained. Nonzero minimum/maximum and zero-timestamp nonzero Values are valid;
no generation history, uniqueness, freshness or monotonicity is inferred.

The Response is owned data, not an ownership-bearing native resource or a release
handle. No acquisition/release pairing, resource cleanup, stored Error, workflow
or lifecycle state is introduced.

### Implementation state, transaction, concurrency and recovery

This shared declaration and support objects implement no generator or retained
Driver state. Stateful Driver behavior stays with its owner. For the selected
monotonic Driver model, the [ordering contract](README.md#stateful-driver-success-ordering)
requires pre-lock time observation/validation and synchronized latest-state
observation, candidate computation, Response finalization and successful commit.
Finalization failure precedes commit. Do not reinterpret this documentation as
permission to move sequence state into Kernel or as evidence that a Driver exists.

Cancellation/lost delivery after a successful commit can leave an unused identity;
it does not imply rollback, replay or safe retry. No cross-replica total order,
restart continuity, arrival/completion ordering, universal deadline or idempotency
promise is added. These external execution effects are not wrapper test claims.

### Compatibility and limitations

Evolving the existing markers is a breaking source change: implementations return
the finalized wrapper, callers access its contained identity, and nil-success
fixtures become rejection cases. Retain the existing deprecated raw-ULID identity
surface. No duplicate modern seam or automatic adapter conceals the break.
Existing shared roles, future and general ULID remain intact. Error pass-through
preserves the complete representation of the selected Kernel version. The separate
unreleased 0.8.0 Error migration is documented in the [Error contract](../../error/README.md).
Facades must reuse exact types and consumers must verify actual resolved graph
compatibility. Kernel OSS 0.7.0 introduces this API; earlier tags retain their
original source contracts. See the [consumer migration guide](README.md#compatibility-and-migration).

## Diagrams

The primary sequence depicts the **prospective revised Error profile** above:
the two local construction labels are System/InvalidInput. It shows the single
no-input execution, external fulfillment, Response verification and unchanged
success/Driver-error paths. Its two construction labels match this revision's
logical-path table. This rendered contract is neither implemented source evidence
nor an additional runtime dispatcher object.

![New Identity contract sequence](diagrams/sequence.svg)

Source: [sequence.puml](diagrams/sequence.puml).

No additional activity/state/class diagram is required: the mutually exclusive
construction outcomes, one-field ownership and ordering limits are fully stated
above. A Driver sequence-state diagram would describe an external implementation.

## Failure and boundary behavior

Missing and nil are distinct exact-message construction failures. Existing Error
propagation retains the complete optional Classification. Response default and public mutation are
forbidden. Non-nil alone establishes neither issuance history nor delivery. No
allocation/panic immunity or infrastructure recovery is introduced. Concurrency
of concrete generation belongs to the Driver; immutable Response sharing and
independent builders add no shared mutable state.

## Verification targets

| Verification target ID | Target kind | Behavioral claim or invariant | Required realization |
| --- | --- | --- | --- |
| NI-T01 | path | Empty builder rejects with exact missing error and absent classification | Empty finalization test |
| NI-T02 | path | Nil candidate rejects with exact nil error and absent classification | Nil finalization test |
| NI-T03 | path | Any nonzero candidate is stored unchanged, including numeric minimum/maximum and zero timestamp | Independent boundary vectors |
| NI-T04 | path | Last setter replaces pending input; finalization validates only that candidate | Nil-to-valid and valid-to-nil cases |
| NI-T05 | path | Builder clones preserve pending state and finalize independently | Empty/nil/valid builder clone cases |
| NI-T06 | path | Response cloning preserves value equality; unequal identities remain unequal | Equal/different finalized values |
| NI-T07 | path | Synchronous no-input marker invocation returns the finalized Response | External concrete implementation and trait object |
| NI-T08 | path | Asynchronous no-input marker invocation completes with the same Response contract | External concrete implementation and Send future |
| NI-T09 | path | Existing Driver Error is preserved, including optional Classification, in both execution models | Pass-through consumer cases using real Error |
| NI-T10 | invariant | Response owns one non-nil Value with immutable access and no public construction bypass | Public negative compiler checks and source review |
| NI-T11 | invariant | Supported traits and exact redacted Debug have no identity leakage in any builder state | Trait checks, formatting assertions and prohibited trait checks |
| NI-T12 | invariant | Construction has no generation, parsing, clock, entropy, persistence or sequence effects | Source review; no simulated measurement proves absence |
| NI-T13 | invariant | Existing canonical ULID, Error, Gateway roles and future are reused without new dependencies | Public identity/build/dependency inspection |
| NI-T14 | invariant | Legacy identity behavior and unrelated exported APIs are preserved | Legacy suites and exact scoped source comparison |
| NI-T15 | invariant | Breaking migration is explicit; no duplicate modern seam or automatic adapter | Consumer documentation and compiler rejection of old binding |
| NI-T16 | invariant | A copied accessor value cannot mutate finalized Response; shared use has no mutable API | Borrow/copy use, Send/Sync checks and source review |
| NI-T17 | invariant | Documentation preserves pre-lock clock validation and synchronized candidate/finalize/commit, without claiming a Kernel Driver implementation | Document fidelity review only; actual Driver/concurrency/commit evidence is external |
| NI-T18 | invariant | Availability, qualification and receipt limits are truthful; wrapper success is not issuance-history or delivery proof | Contract/documentation review; no product/release claim |

NI-T17 is a documentation-fidelity invariant owned here. Concrete Driver
transition/concurrency/cancellation verification remains external and is not
closed by that invariant's documentation review.

## Traceability

Blueprint: `kernel-new-identity-gw@0.2.0`; source role: independently governed
Attestify Kernel foundation. There is no invoked child seam, Handler, Protocol or
Driver blueprint allocated in this package. External user goals remain at their
owners; this supporting contract allocates the accepted technical requirements.

| Upstream local contract revision/obligation | Owned targets | Contribution and limits |
| --- | --- | --- |
| Consumer contract revision 0.2.0, Public paths and invocation | NI-T07–NI-T09, NI-T13 | Same no-input execution models and existing foundational identities |
| Construction and use; Finalization results and errors | NI-T01–NI-T05, NI-T10, NI-T12 | Builder-only exact non-nil finalization; no generator or freshness check |
| Traits and diagnostic formatting | NI-T06, NI-T11, NI-T16 | Structural equality, independent clone and redacted diagnostics; immutable access |
| Stateful Driver success ordering | NI-T17 | Faithful statement of the external ordering obligation; no Driver qualification |
| Compatibility and migration; Verification boundary | NI-T14, NI-T15, NI-T18 | Truthful break, retained compatibility and bounded availability/evidence claims |

Canonical upstream: [New Identity consumer contract, revision 0.2.0](README.md).
Language-specific public signatures remain there. The blueprint introduces no new
behavior or primitive normalization beyond that exact contract.

## Unspecified contract content

None within the bounded wrapper/seam contract. External Driver/framework/facade
implementations are outside this design's availability claims and remain
separately governed.
