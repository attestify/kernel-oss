# New Identity Gateway

**Error mapping revision — Kernel OSS 0.8.0.** Version 0.8.0
implements the selected [Error contract](../../error/README.md#availability-and-effectivity):
missing or nil identity construction returns System/InvalidInput, retaining the
exact messages, unclassified rejection and non-nil success/state/ordering behavior.
Released 0.7.0 retains System/ProcessingFailure and consumer/blueprint revision 0.1.0.
This API does not establish a downstream adoption or integration claim.

[Documentation index](../../README.md) · [Kernel catalog](../../kernel-catalog.md)

Contract identity: **Kernel OSS New Identity Gateway consumer contract, revision
0.2.0**. This revision identifies the consumer document, not a crate version or
Git release tag.

The owned Response and builder were introduced in **Kernel OSS 0.7.0** and remain
available in **0.8.0**, Git tag `0.8.0`. The earlier 0.6.0 markers return bare
`ULID`. Consumer contract revision
0.2.0 identifies this document; it is not the Kernel crate version or release tag.
The released0.7.0 tag retains consumer/blueprint revision0.1.0. The revised
construction-error profile is specified by kernel-new-identity-gw@0.2.0.

## Purpose and boundary

Use the existing New Identity capability when a caller needs a newly issued
identity without supplying input. The approved evolution gives that capability a
finalized owned Response containing one non-nil existing Kernel ULID. It evolves
both existing Gateway markers; it introduces no second modern Gateway, Request,
ULID, Error, Entity, Value or universal Response trait.

Kernel owns the shared contract. A concrete Driver owns generation and its
infrastructure. A consuming Usecase owns its own Response and domain outcomes.
The Gateway Response does not create a persisted resource, caller association,
ownership claim, durable receipt or network-delivery guarantee.

## Public paths and invocation

The existing capability module owns these four names under the approved design:

```text
kernel_oss::gateway::new_identity::{
    NewIdentityGW,
    AsyncNewIdentityGW,
    NewIdentityResponse,
    NewIdentityResponseBuilder,
}
```

The two Response names were introduced in Kernel OSS 0.7.0 and are unavailable
in 0.6.0. The following is interface notation; method bodies are intentionally
omitted.

```text
pub trait NewIdentityGW:
    VoidGateway<Response = NewIdentityResponse> {}

pub trait AsyncNewIdentityGW:
    AsyncVoidGateway<Response = NewIdentityResponse> {}

impl NewIdentityResponse {
    pub fn builder() -> NewIdentityResponseBuilder;
    pub fn identity(&self) -> &ULID;
}

impl NewIdentityResponseBuilder {
    pub fn new() -> Self;
    pub fn identity(self, identity: ULID) -> Self;
    pub fn try_build(self) -> Result<NewIdentityResponse, Error>;
}
```

All supporting types retain their existing Kernel identities:

- `kernel_oss::ulid::ULID` supplies the payload Value.
- `kernel_oss::error::{Error, Kind, Audience}` supplies bounded failures.
- `kernel_oss::gateway::{VoidGateway, AsyncVoidGateway}` supplies the no-input roles.
- `kernel_oss::response::ResponseFuture` supplies the boxed asynchronous future.

Synchronous `execute(&self)` returns `Result<NewIdentityResponse, Error>`.
Asynchronous `execute<'a>(&'a self)` returns
`ResponseFuture<'a, NewIdentityResponse>` from a normal trait method. The future
is `Pin<Box<dyn Future<Output = Result<NewIdentityResponse, Error>> + Send + 'a>>`.
Both roles remain `Send + Sync` and support calls through their marker trait
objects. There is no dummy Request or public `async fn` seam.

## Construction and use

Normal construction begins with `NewIdentityResponse::builder()`. It delegates
to `NewIdentityResponseBuilder::new()`, which delegates to `Default`. All three
entry points produce an unfinished builder with no candidate identity.

The builder privately holds `Option<ULID>`. Its sole setter accepts an already
constructed ULID by value, performs no validation and replaces any previous
candidate. The last setter wins. `try_build(self)` consumes the builder and
checks presence first, then non-nil. Success stores the exact supplied Value in
a privately owned Response field. Construction performs no parsing,
normalization, clock observation, entropy acquisition, identity generation or
persistence.

Usage with Kernel OSS 0.8.0:

```rust
use kernel_oss::gateway::new_identity::NewIdentityResponse;
use kernel_oss::ulid::ULID;

let candidate = ULID::from_parts(1, 42);
let response = NewIdentityResponse::builder()
    .identity(candidate)
    .try_build()
    .expect("nonzero identity finalizes");
assert_eq!(*response.identity(), candidate);
```

This demonstrates finalization of a supplied candidate, not a production generator.
A caller may propagate finalization's bounded Error through its own Result instead
of using the example's deterministic `expect`.

`identity(&self) -> &ULID` borrows the exact stored Value immutably. The caller may
copy that Value using ULID's existing `Copy` support; changing a copied ULID does
not change the Response. There is no mutable accessor or public Response field.

## Traits and diagnostic formatting

| Type | Supported explicit traits | Behavior |
| --- | --- | --- |
| `NewIdentityResponse` | `Clone`, `Debug`, `PartialEq`, `Eq` | Equality compares the contained ULID. Cloning preserves the exact validated Value. |
| `NewIdentityResponseBuilder` | `Clone`, `Debug`, `Default` | Cloning preserves pending state. Each cloned builder must still pass its own finalization. Default creates an empty builder. |

Both types support auto-traits `Send + Sync`. No additional explicit trait
implementations are part of this contract; ordinary Rust blanket implementations
are unaffected. In particular, the Response has no `Default`, `Copy`, `Hash`,
ordering, `Display`, parsing, serialization/deserialization or conversion API.

Custom Debug output is exactly:

```text
NewIdentityResponse([REDACTED])
NewIdentityResponseBuilder([REDACTED])
```

The builder output is identical for an absent, nil or valid pending candidate.
Neither Debug implementation includes the identity. General ULID formatting is
unchanged; callers must treat explicit identity access according to their own
exposure policy.

No public direct Response constructor, field literal, default, unchecked
conversion or alternate construction bypass is provided. Builder construction
only creates unfinished state. Cloning an already valid Response cannot create
a nil Response.

## Finalization results and errors

| Pending candidate | Version 0.7.0 result | Version 0.8.0 result |
| --- | --- | --- |
| Absent | `Error::for_system(Kind::ProcessingFailure, "A new identity response requires an identity.")` | `Error::for_system(Kind::InvalidInput, "A new identity response requires an identity.")` |
| `ULID::nil()` | `Error::for_system(Kind::ProcessingFailure, "A new identity response cannot contain a nil identity.")` | `Error::for_system(Kind::InvalidInput, "A new identity response cannot contain a nil identity.")` |
| Any nonzero Kernel ULID | Finalized Response containing that exact Value | Same finalized non-nil Response behavior |

Both failure profiles have Audience::System and initially absent Classification.
The revised System/InvalidInput means the builder rejected missing/invalid
construction input. The Gateway has no caller Request, but its response builder
still has a construction candidate. Correct rejection protects the non-nil
invariant; it is not evidence that a finalized Response guarantee was violated.
Each exact message discloses no candidate or native diagnostic. Presence remains
checked before nil, later setter values win, clones finalize independently and
no Response, generation, I/O or successful state commit is produced by rejection.
A revision changes no incoming Driver error category or blanket error mapping.

Existing bounded Driver errors propagate unchanged, including any existing
Classification. Consuming applications retain responsibility for safe outward error
mapping.

Non-nil is the additional Response invariant. General Kernel ULID continues to
permit nil. A nonzero Value is accepted even if its timestamp is zero or far in
the future; this Response does not inspect clock freshness or generation history.
Finalization establishes neither uniqueness nor monotonicity, durability,
resource association or successful delivery. Do not stringify and reparse a
Value already represented as Kernel ULID to establish these unrelated claims.

A consuming Usecase may rely on the Gateway Response's non-nil guarantee. Its
own publicly constructible Response must still enforce its complete contract;
this Gateway wrapper cannot validate other independent construction paths.

## Stateful Driver success ordering

The wrapper supplies no generator, clock, entropy source, synchronization or
sequence storage. For a monotonic Driver with the already selected pre-lock
clock observation and Driver-owned sequence, preserve this order:

1. Observe and validate Unix-millisecond time before acquiring the sequence lock.
   Invalid time returns failure without acquiring or modifying sequence state.
2. Acquire the Driver-owned sequence lock.
3. Read the latest prior sequence and compute one candidate using the already
   validated time and the Driver's existing entropy, increment and overflow rules.
4. Finalize the non-nil Gateway Response.
5. Commit the successful candidate to sequence state and return that Response.

Steps 3–5 remain synchronized. A valid pre-lock time observation may precede a
newer committed timestamp; the Driver's existing equal/backward-time rule handles
that case. Do not add a second clock read, retry, reset, fallback or fallible
Response finalization after commit. Returned generation/finalization failures
leave sequence state unchanged. Retain the Driver's existing initial-state,
range, entropy, overflow and synchronization-failure rules.

Cancellation or lost delivery after a successful commit may leave an unused
identity. It does not roll the sequence back or authorize replay or safe retry.
This is a generation success boundary, not atomic network delivery. No
arrival/completion ordering, cross-replica total order or restart continuity is
added. Concrete Driver and composed consumer verification own these guarantees;
Kernel's wrapper tests cannot establish them.

## Compatibility and migration

Changing the existing markers from bare ULID to `NewIdentityResponse` is a
breaking Rust source-contract change. Existing implementations must change their
associated Response and finalize the wrapper. Callers retrieve the Value through
`identity()`. Nil-success fixtures become rejection cases; successful examples
use nonzero identities. No second modern Gateway or implicit adapter hides this
transition.

The already deprecated
`kernel_oss::gateway::identity::IdentityGateway::generate() -> Result<ULID, Error>`
retains its existing signature and behavior. This Gateway preserves the complete
Error; shared Gateway roles and ResponseFuture remain unchanged. The separate
0.8.0 Error update replaces 0.7.0 provenance with optional Classification;
see the [Error contract](../../error/README.md). This Gateway supplies no transport
schema, protocol change, sequence implementation or external consumer migration.

The owned Response API was introduced in Kernel OSS 0.7.0; 0.8.0 adds the revised
construction-error profile above. Pin immutable tag `0.8.0`, rebuild and verify
consumers against their actual resolved crate identities. Earlier tags retain their
original API. Facades must re-export the
exact OSS Response and builder rather
than duplicate them, and verify identity of ULID, Error, shared Gateway roles and
ResponseFuture. Framework invocation and registration compatibility require
separate compiled evidence against the actual dependency graph.

Public contracts are Rust source APIs, not memory-layout, FFI or binary-ABI
promises. See [installation and versioning](../../../README.md) and
[release history](../../../CHANGELOG.md) for the currently available crate.

## Verification boundary

Before claiming implementation or availability, verify against the actual source:

- Empty and nil finalization reject with the exact bounded errors and absent
  classification; nonzero boundary Values are accepted unchanged.
- Replacing a candidate, cloning builders and Responses, equality, immutable
  access and exact redacted Debug follow the contract.
- External sync/async implementations and marker trait-object calls use the real
  library; old bare-ULID marker implementations and construction bypasses fail
  for their intended reason.
- Legacy identity behavior and shared roles remain compatible; this Gateway
  preserves the complete Error of the selected Kernel version.
- Consumer examples, catalog, migration guidance, package contents and the full
  [Kernel verification baseline](../../../README.md#verification) are checked.

Kernel source tests establish wrapper behavior. Concrete Driver verification
establishes sequence failure atomicity, concurrency and cancellation behavior.
Composed qualification establishes consumer-visible behavior and relevant effects.
Facade and framework compatibility, acceptance and release availability each need
their own actual evidence; passing wrapper tests cannot establish those outcomes.

## Design reference

See the [language-neutral Gateway blueprint](blueprint.md) for behavioral paths,
ownership, the sequence diagram and verification targets.
