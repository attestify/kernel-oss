# Error Classification and optional occurrence building

## Availability and effectivity

**This contract describes the implemented, unreleased Kernel OSS 0.8.0 candidate.**
It provides typed suffix-free Origin construction, the exact fifteen Kinds and
optional Classification/occurrence building below. It is not available from a
published release tag. Source tests do not establish component acceptance,
downstream adoption, composed qualification or release availability.

Released **0.7.0** uses the older Descriptor/schema-version/current/origin
provenance model and has neither Classification, ErrorDefinition nor ErrorBuilder.
The earlier unreleased0.8.0 working profile used nine Kinds, full-ARN namespace
input and the longer ErrorOriginNamespace/ErrorOriginCode names; those interfaces
are superseded in this checkout. Keep the published installation coordinate in
the [repository README](../../README.md#add-the-crate) until a compatible immutable
implementation is published and verified. A version string alone proves no API.

All declarations and recipes below describe this checkout unless explicitly
labelled released or historical. The public namespaces have34 callable Origin
cases; GatewayEventHandler remains reserved and unavailable.

The independently governed Attestify Kernel OSS owns this foundational contract.
Classification remains optional: one immutable semantic namespace/code pair on an
ordinary Error. Audience, Kind and message describe the occurrence separately.
Direct constructors remain available. A semantic-owner dictionary is an optional
convenience, not a registry or prerequisite.

## Public contract

The public imports are:

```rust
use kernel_oss::error::{
    Audience, Classification, Error, ErrorBuilder, ErrorDefinition,
    Origin, OriginCode, OriginNamespace, Kind,
};
```

Origin, OriginNamespace, OriginCode and Classification are exported only from
`kernel_oss::error`, alongside Error, ErrorBuilder, ErrorDefinition, Audience and
Kind. No `error::provenance`, public origin forwarding module or crate-root alias
is provided. Origin is unvalidated role/contract input, not an origin/history
container. Its private module location does not make it a formal Value Object.
The prior ErrorOriginNamespace/ErrorOriginCode and released
ErrorProvenanceNamespace/ErrorProvenanceCode names are removed without aliases
in this source contract.

The declaration inventory below specifies the public signatures; it omits method bodies:

```text
OriginNamespace::try_new<S, T>(scope: S, origin: Origin<T>) -> Result<Self, Error>
    where S: Into<String>, T: Into<String>
OriginNamespace::try_new_static(scope: &'static str, origin: Origin<&'static str>)
    -> Option<Self> [const fn]
OriginNamespace::as_str(&self) -> &str
OriginNamespace: kernel_oss::values::Value<ValueType = str> + std::fmt::Display
OriginCode::try_new(impl AsRef<str>) -> Result<Self, Error>
OriginCode::try_new_static(&'static str) -> Option<Self>       [const fn]
OriginCode::as_str(&self) -> &str
OriginCode: kernel_oss::values::Value<ValueType = str> + std::fmt::Display
Classification::new(OriginNamespace, OriginCode) -> Self [const fn]
Classification::namespace(&self) -> &OriginNamespace
Classification::code(&self) -> &OriginCode

Error::new(Audience, Kind, impl Into<String>) -> Self
Error::for_user(Kind, impl Into<String>) -> Self
Error::for_system(Kind, impl Into<String>) -> Self
Error::builder() -> ErrorBuilder
Error::audience(&self) -> Audience
Error::kind(&self) -> Kind
Error::message(&self) -> &str
Error::is_user(&self) -> bool
Error::is_system(&self) -> bool
Error::classification(&self) -> Option<&Classification>
Error::has_classification(&self, &Classification) -> bool
Error::try_with_attached_classification(&self, Classification) -> Result<Self, Error>
Error::without_classification(&self) -> Self
```

Error keeps its existing public `audience: Audience`, `kind: Kind` and
`message: String` fields. Direct constructors are infallible, accept no
classification and start unclassified. The builder is an additional supported
construction choice; it does not replace these constructors or mutate a finalized
Error. Error Display remains exactly its human-readable message.

Namespace, Code, Classification and Error support Clone, Debug and complete
Eq/PartialEq. Error equality includes audience, kind, message and the complete
optional classification. Error has no Hash, Copy or Default. The bounded
values have no Copy, Default or public mutation shortcut. Classification has
no cross-field validator: its two supplied values are already valid.
Namespace construction retains complete validated text without a caller borrow.
Code may retain owned runtime or borrowed static text; equal text has the same
semantic identity across establishment modes. Public source contracts
make no memory-layout, FFI or binary-ABI guarantee.

OriginNamespace and OriginCode implement the existing
`kernel_oss::values::Value` interface with `ValueType = str`.
Its `value(&self) -> &str` borrows exactly the complete canonical text returned
by `as_str()`; the existing accessor remains available. Both finalized Values
implement their own `std::fmt::Display`. Default `{}` formatting and the resulting
blanket `ToString` produce that exact text for runtime and static values, without
labels, quotes, added newlines, trimming, escaping or normalization. Formatting
performs no validation or mutation and propagates formatter write failure as
`std::fmt::Error`, without creating a Kernel Error. This specifies default
formatting only and adds no formatting-flag feature. Debug remains separate.
Classification retains its named namespace/code accessors; no scalar Value
accessor or canonical textual formatter is invented for that composite. Raw
Origin remains unvalidated construction input, outside these finalized-Value
implementations.

## Validation

### Error namespace

The exact suffix-free grammar is:

```text
arn:error:<scope>:<role>:<contract>
```

Scope and contract each match `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`. Validate them
individually before assembly; a colon, including an attempted realization suffix,
is invalid field input. The complete namespace is at most **128 ASCII bytes**.
There is no independent 32-byte slug cap, normalization or inferred role/scope.

Product-owned definitions use their explicitly assigned fixed application name.
Reusable library-owned definitions use their explicitly assigned fixed owning
library/component scope across consuming applications. Never infer the assignment
from Cargo, a caller, process, deployment, environment or directory. A transfer of
semantic authority requires an explicit migration; moving source does not rename
an identity. Contract identifies its actual governed owner, not a substituted
parent, type name or display label.

The closed input enum is:

```rust
pub enum Origin<T> {
    Kernel(T),
    KernelValue(T),
    KernelGateway(T),
    KernelUsecase(T),
    DomainKernel(T),
    Usecase(T),
    Gateway(T),
    Value(T),
    UsecaseEventHandler(T),
    Application(T),
    ApplicationConfiguration(T),
    ApplicationComposition(T),
    ApplicationRegistration(T),
    ApplicationRuntime(T),
    GatewayDriver(T),
    GatewayDriverConfiguration(T),
    GatewayAdapter(T),
    GatewayProtocol(T),
    GatewayExtension(T),
    UsecaseExtension(T),
    IoDriver(T),
    CliDriver(T),
    CliDriverConfiguration(T),
    CliCommand(T),
    ServerDriver(T),
    ServerDriverConfiguration(T),
    ServerRoute(T),
    CliCommandAdapter(T),
    ServerRouteAdapter(T),
    IoProtocol(T),
    ClientDriver(T),
    ClientConfiguration(T),
    Datastore(T),
    DatastoreConfiguration(T),
}
```

The ontology contains 35 role entries. The enum exposes **34 callable cases**;
GatewayEventHandler remains reserved pending a separate governing architecture
contract. That reservation grants no delivery behavior, new seam or permission.
All other role names identify existing governed responsibilities; a role string
itself neither grants architecture authority nor proves semantic ownership.

| Origin case or reserved entry | Exact role literal |
| --- | --- |
| `Kernel` | `kernel` |
| `KernelValue` | `kernel:value` |
| `KernelGateway` | `kernel:gateway` |
| `KernelUsecase` | `kernel:usecase` |
| `DomainKernel` | `domain:kernel` |
| `Usecase` | `domain:usecase` |
| `Gateway` | `domain:gateway` |
| `Value` | `domain:value` |
| `UsecaseEventHandler` | `domain:event-handler` |
| `Application` | `application` |
| `ApplicationConfiguration` | `application:configuration` |
| `ApplicationComposition` | `application:composition` |
| `ApplicationRegistration` | `application:registration` |
| `ApplicationRuntime` | `application:runtime` |
| `GatewayDriver` | `gateway:driver` |
| `GatewayDriverConfiguration` | `gateway:driver:configuration` |
| `GatewayAdapter` | `gateway:adapter` |
| `GatewayProtocol` | `gateway:protocol` |
| `GatewayEventHandler` (reserved; governing contract pending) | `gateway:event-handler` |
| `GatewayExtension` | `domain:gateway:extension` |
| `UsecaseExtension` | `domain:usecase:extension` |
| `IoDriver` | `io:driver` |
| `CliDriver` | `io:driver:cli` |
| `CliDriverConfiguration` | `io:driver:cli:configuration` |
| `CliCommand` | `io:driver:cli:command` |
| `ServerDriver` | `io:driver:server` |
| `ServerDriverConfiguration` | `io:driver:server:configuration` |
| `ServerRoute` | `io:driver:server:route` |
| `CliCommandAdapter` | `io:driver:cli:command:adapter` |
| `ServerRouteAdapter` | `io:driver:server:route:adapter` |
| `IoProtocol` | `io:protocol` |
| `ClientDriver` | `client:driver` |
| `ClientConfiguration` | `client:driver:configuration` |
| `Datastore` | `datastore` |
| `DatastoreConfiguration` | `datastore:configuration` |

All callable roles use the same two-argument runtime/static construction. There
is no realization suffix, implementation field, adapter-specific constructor or
arbitrary/custom role. The enum constructor itself does not validate or return
Result. Reject malformed/empty/uppercase/non-ASCII/slashed/escaped/query/fragment
or colon-injected scope/contract, and reject overlength complete text. No full-ARN
constructor, From/TryFrom/FromStr, deserialization, public static helper or raw
builder input bypasses typed role selection. `as_str()` is a read view, not a
promise of raw-string reconstruction; clone a validated namespace to reuse it.

Keep Domain Usecase-local and same-Domain shared Gateways under `domain:gateway`;
only actually Kernel-governed foundational Gateway contracts use `kernel:gateway`.
Extensions retain their real concern and preserve the wrapped Result; configuration
roles retain their actual Application, I/O, Client, Datastore or Gateway Driver
owner. No core Usecase/Domain-or-Kernel Gateway configuration family is added.
Detailed [role and ownership rationale](design.md#role-mapping-and-realization-policy)
explains these assignments without creating a second behavioral contract.

### Assigning and preserving identity

Assign the meaning to its actual semantic contract before selecting the role or
name. The detector, caller, imported type or source package does not establish
that authority. Resolve missing or conflicting ownership before assignment.
Record the fixed product/library-scope selection alongside the vocabulary in the
existing governing contract; no new metadata key or runtime discovery is added.

1. For a blueprint-governed owner, parse its exact selected `blueprint.toml` and
   take `blueprint_id` verbatim. Select the role from `blueprint_type` and, for
   I/O, `blueprint_variant`; optional `source_project_role` only corroborates the
   ownership. A command or route keeps its own child ID, including suffixes,
   rather than its executable Driver's ID. Its adapter keeps that governing command/route ID, or the explicitly approved
   parent-owned contract ID where that is the actual contract; no suffix is added.
2. For a parent-owned responsibility, use the existing governing parent's
   `blueprint_id`. Application configuration, composition, registration and
   runtime can use the same Application ID with their distinct role forms.
   Helpers under the same role/contract share the vocabulary, with separate
   codes for separate meanings. Do not fabricate child blueprints or source-path
   IDs. Independently governed Usecases, Gateways, Handlers, Drivers, Protocols,
   Clients and datastores retain their own actual contract IDs.
3. For a canonical Kernel/Domain Kernel or other legitimately definition-governed
   owner without `blueprint_id`, reuse its existing stable declared contract ID.
   Bind the fixed slug to the existing canonical path, stable section and exact
   revision in that definition's error-definition section. If no ID exists,
   propose and review a lowercase contract slug there before implementation
   readiness. There is no universal `definition_id` field; paths, fragments and
   hashes are evidence references, not automatic ARN segments. Do not synthesize
   a filename ID, create a registry or add a definition document solely to get
   a name.
4. Do not include a realization/implementation suffix. A Realization Specification
   governs implementation and evidence, not another namespace field. Before
   migrating an old suffix-bearing pair, inspect its actual assigned meaning.
   Do not strip suffixes and collapse distinct meanings without owner review;
   distinct failures retain distinct fixed codes or actual owning contracts.
5. Check uniqueness of the complete namespace/code assignment. Preserve its exact
   text and meaning across source moves, package changes and contract revisions.
   A materially different meaning gets a new code; never reuse a retired pair.
   An actual transfer of semantic authority requires an explicit contract and
   migration decision. Versions/hashes remain traceability evidence; do not
   encode a replacement descriptor version in the namespace, code or other field.

Values outside the Domain retain their actual owning Kernel, Application, I/O,
Gateway or Client role and their independently approved Value blueprint ID when
one exists; otherwise use the governed parent. Entity/Strategy categories do not
create extra roles. A default/alternate implementation or decorator keeps the
owning seam identity for the same meaning; a genuinely separate concern uses its
actual approved owner. Parent-owned requests, responses and ordinary messages use
their seam/Protocol owner; a dedicated Event with its own Value blueprint keeps
that Value identity. Builders, handles, validators, definition helpers,
HealthChecks and Logger integrations likewise use their actual contract owner.
Transport-only configuration remains I/O-owned. Documents, tests, generated
assets, migrations and delivery records allocate no independent production
vocabulary merely by existing.

An adapter translating to a Domain Gateway meaning uses that Gateway's
`domain:gateway` identity; the adapter branches cover distinct governed
realization meanings only. Non-CLI/Server I/O adapters retain their actual
Driver/Protocol contract rather than borrowing a command/route role. A genuinely
new architecture family requires explicit selection. Shared Protocol meanings
keep the Protocol's identity across compatible Drivers; a format binding alone
does not create a new owner. Any contract spanning I/O and Gateway boundaries
needs its actual canonical owner/dependency design resolved before role assignment.

### Code

Code is **1–64 ASCII bytes**, matching `[a-z][a-z0-9_]*`: a lowercase letter,
then zero or more lowercase letters, digits or underscores. Code is owned by
its namespace. Uppercase, leading digits, hyphens, whitespace, non-ASCII and
empty/overlength input are invalid. There is no normalization or fallback.

### Runtime and compiled construction

Runtime namespace construction consumes scope/contract text through `Into<String>`
once each; literal and owned String inputs work without Clone/Debug/Default/
Send/Sync requirements on supplied input. Scope and contract can have different
input types. The complete namespace outlives temporary input owners. Code keeps
its independent `AsRef<str>` runtime constructor and exact 1–64-byte grammar.
No arbitrary user conversion/panic/allocation-failure recovery is promised.

The namespace static constructor accepts concrete borrowed static input and
returns Some(complete namespace) or None under the same field/length rules.
It allocates nothing, performs no I/O and does not panic. It must assemble a
complete validated value during const evaluation; storing raw parts for later
formatting is insufficient. Runtime and static text identities agree. A private
const-compatible representation supplies this behavior without unsafe code,
production macros or new dependencies; its memory layout is not public contract.
Code static construction retains its separate borrowed validated representation.

A completed compiled definition is a typed const or static Classification.
Its initializer must reject invalid fixed source, for example:

```rust
use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};

const LOOKUP_FAILED: Classification = Classification::new(
    OriginNamespace::try_new_static(
        "user-application", Origin::Gateway("find-user-gw"),
    ).expect("the fixed namespace must be valid"),
    OriginCode::try_new_static("lookup_failed")
        .expect("the fixed code must be valid"),
);
```

The expect executes while compiling this initializer. Calling the const function
in ordinary executable/startup/lazy code, retaining a raw string constant, or
storing an Option::None does not establish a completed compiled definition.
Executable runtime preparation stays fallible. Compiled definitions do not make
Error occurrence allocation or builder finalization infallible/allocation-free.

| Runtime rejection | Audience | Kind | Exact stable message |
| --- | --- | --- | --- |
| Invalid namespace | System | InvalidInput | `Error origin namespace is invalid.` |
| Invalid code | System | InvalidInput | `Error origin code is invalid.` |

These origin diagnostics replace the released `Error provenance namespace is invalid.`
and `Error provenance code is invalid.` spellings. They do not imply the old
grammar/container.
They echo no supplied text, and the returned Error is unclassified.

## Kind selection

The public enum has exactly the following fifteen unit variants at
`kernel_oss::error::Kind`. It remains independent of Audience, Classification,
message, architectural location and transport policy. Retain Clone, Copy, Debug,
Eq/PartialEq and Hash; Debug uses the exact member names. No stable discriminant,
wire encoding, memory layout, Default, alias or non_exhaustive change is selected.
Error itself still has no Hash. A product need not emit every shared category.

| Category | Use only when | Do not use when |
| --- | --- | --- |
| `InvalidInput` | A submitted operation parameter or construction candidate violates its declared input constraints. Audience can be User or System. | Bad stored or upstream data when the operation parameters are valid; unmet business state; quota use. |
| `NotFound` | A required target is absent and the actual operation contract treats that absence as failure. | An optional absent value, empty successful listing, hidden existence in a public response, or generic dependency outage. |
| `AlreadyExists` | A create-only operation requires a new distinct resource but its identity/name is already occupied. | A successful idempotent replay; stale expected revision; every native uniqueness violation without knowing the operation. |
| `Unauthenticated` | Required identity proof is absent, invalid or expired for this operation. | An established identity lacks permission; an authenticated quota is exhausted; any authentication component failure. |
| `PermissionDenied` | The relevant authorization policy denies the requested action to an established subject. | Missing/invalid identity proof, capacity limits, all operating-system access errors, or safe public concealment alone. |
| `Conflict` | The operation cannot complete because a competing update/transaction or expected revision conflicts with its required state. | Create-only duplicate identity; unrelated business prerequisite; generic native database error. |
| `FailedPrecondition` | An otherwise valid supported action cannot proceed until a declared business/resource/lifecycle prerequisite is satisfied. | Invalid parameters; a more specific absence, duplicate, permission, competing update, capacity, deadline or support condition. |
| `ResourceExhausted` | A declared quota, allocation or bounded capacity required for this operation is exhausted. | A static input-length limit; denied permission; shutdown admission; every allocation failure. |
| `Unavailable` | A capability required for the operation is currently unable to serve or be reached, under its actual failure contract. | Every Gateway failure; an expired deadline; invalid configuration; a known quota cause; permitted permanent lack of support. |
| `TimedOut` | An explicitly owned time limit for the operation/observation has expired and its contract selects failure. | Explicit cancellation without expiry; merely slow work; an unavailable dependency before expiry; a successful finite observation. |
| `Cancelled` | An explicit cancellation signal is the selected terminal failure under the applicable operation contract. | A deadline alone; any Interrupted native call; late cancellation after success; a normal cancelled response variant. |
| `InvalidData` | A valid operation encounters stored or supplied dependency data that violates the required data/representation contract. | A request payload that violates its own input contract; undocumented prose; unsupported but valid format; automatic proof of a local bug. |
| `Unsupported` | An otherwise valid requested capability is outside the explicitly selected implementation/profile support, and the governing contract permits that outcome. | Invalid vocabulary; temporary unavailability; bypassing an obligation to implement a promised capability; an unimplemented TODO. |
| `Internal` | There is evidence that the implementation violated an actual invariant or guarantee, and the contract permits returning that recoverable failure. | Correct input rejection, an expected business rejection, arbitrary external failure, or a catch-all for missing engineering analysis. |
| `Unknown` | A real failure reaches an approved opaque/unrecognized structured-error fallback and the available facts do not establish a more specific meaning. | Known structured failures; unperformed analysis; a missing mapping for a documented case; silently replacing a newly added enum variant. |

Choose from established operation facts in the owning failure path. Preserve its
approved validation/decision order; no universal category priority permits probing
a protected resource before authorization. Successful optional absence, handled
native conditions, successful unhealthy observations and declared draining/cancelled
response variants remain success where their actual contracts say so.

Kind alone selects no public status/message disclosure, severity, retry safety,
commit/rollback, cancellation completion or cleanup. Preserve a suitable Error
across seams; native codes require their actual operation/Driver mapping. Unknown
requires a declared opaque/unrecognized failure fallback, not missing engineering
analysis. Correct rejection of an invalid construction candidate protects an
invariant; Internal requires an actual violated guarantee.

Input minimum/maximum details use InvalidInput plus existing precise owner
meaning/message; GatewayError/UsecaseError are not retained as location categories.
Actual Unexpected/ProcessingFailure paths require their individual migration;
no blanket Internal/Unavailable/Unknown substitution is valid. Declare/test Kind,
Audience, meaning, message class, optional fixed pair and final Result/state at
the existing owner. No new classification or code is mandatory merely for an
enum rename.

| Revised example | Selected tuple and result | Closest exclusion |
| --- | --- | --- |
| Correctly configured required lookup dependency cannot currently serve; no expired deadline or more-specific cause | System/Unavailable, `User lookup is unavailable.`, unchanged declared lookup definition where applicable; return the failure | Confirmed required absence is NotFound; expired owned deadline is TimedOut. |
| Valid request reads malformed or mismatched stored/dependency representation | System/InvalidData, `Stored user identity does not match the request.` for the mismatch case, its declared `stored_identity_mismatch` pair | Malformed submitted request is InvalidInput; a proven local finalized-state guarantee violation needs its actual Internal contract. |
| Invalid OriginCode candidate | System/InvalidInput, exactly `Error origin code is invalid.`, unclassified; no finalized Code | Correct rejection is not Internal. |
| NI builder absent/nil candidate | System/InvalidInput; the exact two [NI errors](../gateway/new_identity/README.md#finalization-results-and-errors); unclassified; no finalized Response | The no-input Gateway shape does not make its builder's invalid candidate a caller request or proven implementation invariant breach. |
| Classified Error receives another attachment | System/FailedPrecondition, exact reconstruction error below; unclassified rejection and original preserved | No resource identity collision or competing update is established. |

### SignatureAlgorithm failure categories

Functions used as the existing
`kernel_oss::algorithms::signature_algorithm::SignatureAlgorithm` interface
receive bytes and return a Signature or an ordinary Error. In this revised
profile, every returned Error has Audience::System. Empty input data is rejected
with Kind::InvalidInput. For other signing failures, each implementation declares
and returns the most specific supported Kind justified by its established cause,
using the meanings and exclusions above. Kind::Unknown is appropriate only for
an actual declared opaque/unrecognized fallback when the available facts cannot
establish a more specific cause; missing engineering analysis is insufficient.

This changes the permitted failure categories of the existing interface. Its
function alias and input/output types remain unchanged; Classification stays
optional. The earlier two-Kind restriction is superseded in this checkout; the alias and
input/output types remain unchanged.

## Definition input

The one common access contract is:

```rust
use kernel_oss::error::Classification;

pub trait ErrorDefinition {
    fn error(&self) -> Classification;
}

impl ErrorDefinition for Classification {
    fn error(&self) -> Classification {
        self.clone()
    }
}

impl<T: ErrorDefinition + ?Sized> ErrorDefinition for &T {
    fn error(&self) -> Classification {
        <T as ErrorDefinition>::error(*self)
    }
}
```

These excerpts specify Kernel ownership of the common access contract. Retrieval
returns one already prepared Classification; it does not construct/register a
dictionary, validate new input or perform I/O. There are no supertraits,
inherited behavior, default method bodies or Clone/Debug/Default requirements
on a supplied definition. A shared trait-object reference is supported through
the `?Sized` forwarding implementation. Purity is an implementer contract,
not a compiler-enforced effect guarantee for arbitrary implementations.

The inherent builder setter accepts owned or borrowed definition input directly,
including a compiled enum case, a borrowed runtime dictionary entry, a
Classification or its borrow. It invokes `error()` **once during collection**
and stores only the returned owned Classification. It retains no supplied
definition, callback, trait-object container, generic parameter or borrow.
Repeated setters each retrieve once and replace the prepared value. Cloning or
finalizing the builder does not retrieve again. The input/entry owner may cease
to exist before the builder is cloned or finalized. Calling this inherent
setter does not require importing ErrorDefinition or writing `.error()` first.
Cloning bounded prepared storage may allocate; no zero-allocation guarantee is
made for retrieval.

### Optional semantic-owner dictionaries

For one prepared identity, a Classification is enough. For several related
fixed failures, the semantic owner may use either a complete fallible runtime
dictionary or a compiled enum with typed Classifications. Both forms are
optional, and a dictionary with several entries is not itself one definition:
select the appropriate entry/case. Neither form registers anything with Kernel.

The teaching lookup uses a correctly configured required dependency
that currently cannot serve, with no expired deadline or more-specific established
cause. The mismatch case is a valid request encountering invalid stored/dependency
representation, not an inferred local bug. The fixed teaching mappings are:

| Selected case or getter | Code | Occurrence audience / kind / exact message |
| --- | --- | --- |
| `FindUserErrorDictionary::LookupFailed` or runtime `lookup_failed()` | `lookup_failed` | System / Unavailable / `User lookup is unavailable.` |
| `FindUserErrorDictionary::StoredIdentityMismatch` or runtime `stored_identity_mismatch()` | `stored_identity_mismatch` | System / InvalidData / `Stored user identity does not match the request.` |

Both use `arn:error:user-application:domain:gateway:find-user-gw`. A compiled
enum's pure `error()` selects its already established typed constant. A runtime
`FindUserRuntimeErrorDictionary::try_new()` prepares the complete set before
publishing it; private entry fields hold a generic prepared entry type and
getters borrow those entries. Entry construction remains private to its
dictionary owner. Getter/entry retrieval does not perform lazy preparation.
Occurrence fields are separately supplied for the actual failure; classification
alone selects no audience, kind or message. Successful absence stays success.

These are teaching names and meanings, not Kernel exports or an actual product
contract adoption. A semantic owner that needs only one isolated definition or
unclassified Errors need not create a dictionary. A runtime constructor has its
actual fallible contract; do not add configurable identities solely to fabricate
invalid states in an otherwise fixed teaching dictionary.

## Error builder

The builder accepts either a complete namespace or the parts needed to
construct one. Origin supplies the closed role and contract name. Scope supplies
the fixed application/library owner. OriginCode is the failure code paired with
the completed namespace; it is not a contract ID or a segment of namespace text.

The consuming setter signatures are:

```text
ErrorBuilder::system(self) -> Self
ErrorBuilder::user(self) -> Self
ErrorBuilder::audience(self, Audience) -> Self
ErrorBuilder::kind(self, Kind) -> Self
ErrorBuilder::message(self, impl Into<String>) -> Self
ErrorBuilder::scope(self, impl Into<String>) -> Self
ErrorBuilder::origin<T: Into<String>>(self, Origin<T>) -> Self
ErrorBuilder::namespace(self, OriginNamespace) -> Self
ErrorBuilder::code(self, impl Into<String>) -> Self
ErrorBuilder::classification(self, impl ErrorDefinition) -> Self
ErrorBuilder::try_build(self) -> Result<Error, Error>
```

scope and code convert to owned text during collection. origin converts its
contract input once and retains owned pending data selected by that enum case;
it retains no caller borrow or generic input type. The builder stays nongeneric
and has no input lifetime. This introduces no public role-string setter, callback,
new public input wrapper or Origin history field on the completed Error.
namespace moves an already validated complete value. Setters collect without
validation; namespace creation/validation for the origin route happens in try_build.
No Clone, Debug, Default, Send or Sync bound is added to supplied Origin input.

classification still invokes error() exactly once during collection and stores
only its returned owned Classification. Builder Clone and finalization do not
retrieve again. Dictionaries remain optional and retrieval performs no preparation
or registration. The existing manual Clone/Debug/empty Default behavior must cover
all new pending fields while preserving invalid and partial inputs until build.
No additional public trait on Origin is needed merely to implement builder Clone.

Each setter replaces its own slot only. system, user and audience still assign
the same audience slot. namespace does not clear origin or scope, and those setters
do not clear namespace. A prepared definition and any of scope/origin/namespace/code
remain mixed forms and are rejected in either collection order, even when they
would name the same classification.

### Namespace choice and partial inputs

When an explicit namespace is present, use it. Do not construct, validate or compare
the unused scope/origin fallback, regardless of setter order. The explicit namespace
already contains its scope, role and contract. A code is still required.

Without an explicit namespace, scope, origin and code must all be present to build
a classification. Construct the namespace from scope and origin, validate the code,
and compose the pair. Code supplies the failure identity after namespace assembly.
No scope is inferred from the environment, current caller or application process.

No classification inputs at all means unclassified construction, as the owner
confirmed. Any scope, origin, namespace or code counts as classification input;
partial data is an error. A scope alone is therefore partial data, not an implicit
classification default. A blank supplied field is present and invalid, not absent.

| Inputs after required occurrence fields | Result |
| --- | --- |
| No scope, origin, namespace, code or prepared definition | Unclassified Error |
| Prepared definition only | Its collected owned Classification |
| Namespace and code | Explicit namespace/code; scope/origin fallback, if supplied, is unused |
| No namespace; scope, origin and code present | Construct namespace in try_build, then produce its Classification |
| No namespace; any incomplete subset of scope/origin/code | Incomplete-classification build Error |
| Namespace without code | Incomplete-classification build Error |
| Prepared definition plus any scope/origin/namespace/code | Mixed-form build Error |

In this teaching scenario a correctly configured required lookup dependency
currently cannot serve. No owned deadline has expired and no more-specific cause
is established. The origin route is:

```rust
use kernel_oss::error::{Error, Kind, Origin};

fn lookup_failure_from_origin() -> Result<Error, Error> {
    Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable while reading PostgreSQL.")
        .scope("user-application")
        .origin(Origin::Gateway("find-user-gw"))
        .code("lookup_failed")
        .try_build()
}
```

It produces namespace `arn:error:user-application:domain:gateway:find-user-gw`
and code `lookup_failed`. Removing origin, scope or code from that attempted
classification must return a build Error. Removing all three classification
setters instead produces an ordinary unclassified Error.

### Finalization order and diagnostics

Keep this exact order:

1. Require audience.
2. Require kind.
3. Require message presence, permitting empty/whitespace text unchanged.
4. Reject a prepared definition mixed with any namespace-construction/code input.
5. If there is no classification input, construct an unclassified Error; if only
   a prepared definition is present, use its already collected value.
6. For the remaining inputs, require code and either an explicit namespace or
   both scope and origin. Otherwise return the existing incomplete-pair Error.
7. Use the explicit namespace, or validate/assemble one from scope and origin.
8. Validate code, compose Classification, then construct the occurrence Error.

| Condition | Exact unclassified System/InvalidInput message |
| --- | --- |
| Audience absent | Error audience is required. |
| Kind absent | Error kind is required. |
| Message absent | Error message is required. |
| Prepared definition plus any namespace-construction/code input | Error classification must use either a Classification or namespace and code, not both. |
| Attempted classification lacks code or a complete namespace source | Error classification requires both namespace and code. |
| Invalid used scope/origin or overlength assembled namespace | Error origin namespace is invalid. |
| Invalid code | Error origin code is invalid. |

The existing incomplete-pair message means the caller must supply namespace/code
or enough scope/origin inputs to construct that namespace. No new failure kind or
diagnostic category is added. Incomplete inputs are rejected before validating
present fields; the used namespace is validated before code. Unused fallback
inputs cannot make an explicit namespace/code path fail.

A caller's explicit OriginNamespace::try_new(...)? can still fail before the
builder is called. The origin fallback deliberately delays namespace validation
to try_build, after required occurrence fields and completeness checks. Preserve
these distinct timings in tests and examples. No builder failure recursively
invokes the builder, leaks supplied input or mutates an existing Error.

Required verification covers all classification-input presence combinations,
explicit namespace precedence in both setter orders (including invalid unused
fallback data), partial versus absent inputs, namespace-before-code failure,
last-wins per slot, prepared-input conflict/retrieval, input-lifetime independence
and independent pending-state clones. These are contract obligations; the target inventory alone is not execution,
acceptance, facade support or product qualification evidence.

The builder is nongeneric, has no input lifetime and starts with empty manual
Default through Error::builder(). It has no extra new/build/build_or_default or
finalized-field mutation shortcut. Manual Clone and Debug preserve all owned
pending slots, including invalid/partial input, with independent finalization;
there is no builder Eq/Hash/Copy or default finalized Error.

With required occurrence fields present, the five classification presence bits
partition32 cases: one absent/unclassified, one prepared-only, four explicit
namespace+code cases with arbitrary unused fallback, one complete fallback,
ten incomplete cases and fifteen mixed-form cases. Required audience/kind/message
presence expands the reasoning inventory to256 combinations. These numbers
specify coverage, not executed tests or a requirement for one test per row.

## Error reconstruction

`classification()` borrows the optional one-pair identity;
`has_classification(&expected)` compares the complete pair. Attachment accepts
an already prepared Classification only while the Error is unclassified. It
returns a separate reconstructed Error and preserves the original. Rejected
attachment returns this separate, unclassified failure without modifying the
source:

| Failure | Audience | Kind | Exact stable message |
| --- | --- | --- | --- |
| Classification already present | System | FailedPrecondition | `Error classification cannot be attached because it is already present.` |

`without_classification()` is infallible, preserves all outer fields, and leaves
the source unchanged whether initially classified or unclassified. No source
chain, origin, derivation/replacement history or arbitrary metadata is carried.
Pass through an already suitable Error unchanged; translating a failure into a
different meaning belongs to the actual receiving contract, not an automatic
Kernel derivation policy. No success Response wrapper replaces `Result<T, Error>`.

## Verification boundary

The following **local contract targets** define the required obligations.
This target inventory does not itself establish passing tests, component acceptance
or consumer qualification. The targets use their own identities; historical
legacy provenance test labels do not acquire new meanings.

| Target | Required behavior or invariant | Required kind of evidence |
| --- | --- | --- |
| EC-T01 | Exact enum-only suffix-free namespace; 34 callable role mappings/35-entry ontology with GatewayEventHandler reserved; individual slugs and whole128-byte bound; fixed scope, no normalization or raw bypass | Actual runtime/static vectors, role/ownership review, exact failure/None and intended unavailable-route controls |
| EC-T02 | Exact code grammar and 1–64-byte limits with retained bounded runtime errors | Public runtime/static vectors, boundary and invalid cases |
| EC-T03 | OriginNamespace/OriginCode/Classification complete identity, immutable finalized values and runtime/static equivalence; Namespace/Code implement existing Value with ValueType=str and value() equal to as_str(), own exact canonical Display/blanket ToString and formatter-write failure propagation; raw Origin is input only; exact error-root exports | Public comparison/access/clone and formatting consumers, Code1/64-byte and Namespace128-byte valid boundaries, runtime/static agreement, failing-writer propagation and unchanged values; input lifetime/visibility/compiler controls and source review |
| EC-T04 | Completed typed const/static namespaces/codes/Classifications; invalid fixed fields/composed length fail during initialization | Real SDK positive first, intended const-evaluation failures with otherwise-correct typed setup; lifetime/raw-route failures separate |
| EC-T05 | Exact fifteen-Kind profile/meanings/manual traits and ordinary occurrence constructors, fields/accessors/Display; direct Errors start unclassified | All actual variants and ordinary constructors, exact Debug/identity, applicable real producer/selection cases and empty/whitespace/Unicode messages |
| EC-T06 | Complete Error equality, absent/present distinction and namespace/code differences; no selected Hash/Copy/Default | Full-state comparisons, relevant compiler rejection and API review |
| EC-T07 | Attach only when absent; rejected attachment is exact System/FailedPrecondition; compare/clear preserve original and outer fields | Real reconstruction success/failure/nearest-state-boundary and complete original Error preservation |
| EC-T08 | Exact ErrorDefinition declaration and Kernel Classification/reference forwarding; pure prepared retrieval, no extra input trait bounds | Actual owned/borrowed/trait-object consumers, real implementation review and intended signature/bound rejections |
| EC-T09 | One collection-time retrieval; own only returned value; builder outlives input; clone/finalize do not retrieve | Instrumented ordinary consumer count/lifetime cases and actual source review; instrumentation does not prove arbitrary implementer purity |
| EC-T10 | Occurrence presence and exact conflict/completeness/used-namespace/code ordering; eager explicit-constructor versus deferred fallback timing | Missing/combined-invalid full Error assertions, empty messages, direct nonrecursive bounded failures and both timing paths |
| EC-T11 | All absent/prepared/explicit namespace/fallback/partial/mixed presence combinations; explicit namespace wins over unused fallback in both orders | Complete presence partition, invalid unused scope/origin, blank/partial/equal-pair conflict and actual source review |
| EC-T12 | Audience last-wins and each independent slot; runtime scope/Origin contract/code collection owns converted text once without extra input bounds | Ordered setter/conversion-count/borrow-ended input and lifetime cases through actual constructors/builder |
| EC-T13 | Empty manual builder Default and independent owned Clone/Debug across every new slot; no default finalized Error or inherited behavior | Pending invalid/partial clones, source/API review and intended unavailable traits/routes |
| EC-T14 | Actual runtime/compiled teaching definitions and complete revised occurrence mappings; dictionaries optional; classification-only translation guarded by complete source pair plus System/Unavailable, unmatched Errors unchanged | Real recipe sources, Unavailable/InvalidData facts and full matching/unmatched results, complete displayed contexts, simple/unclassified/pass-through controls |
| EC-T15 | Remove released Descriptor/version/history APIs and earlier ErrorOriginNamespace/ErrorOriginCode/raw namespace routes; no provenance/origin forwarding module or compatibility aliases | Actual independent compiler negatives with new SDK positive first, export review and explicit breaking migration |
| EC-T16 | Complete Error pass-through across sync/async Gateway and Handler; NI local missing/nil producers use exact System/InvalidInput while non-nil Response behavior remains | Existing real seam/NI/Handler consumers, full typed tuples, original Results/state, valid and rejected construction cases |
| EC-T17 | Independently buildable OSS mechanism; no product registry, runtime I/O, callbacks, metadata loader or hidden definition preparation | Actual dependency/source review and full provider checks; no copied SDK |
| EC-T18 | Accurate current-versus-revised availability, exact public paths, fixed product/library scope and actual semantic owner/contract assignment, stable pair meanings and migration | Governing metadata/definition review, no suffix collapse, real public API/docs/example checks and scoped receipt limits |
| EC-T19 | Verification-only instrument fidelity: ordinary construction does not retrieve or change its supplied observation; each direct retrieval returns the complete configured Classification and increments the external invocation count once | The instrument's ordinary constructor/real trait interface and external observations; these checks do not call or prove the Error builder |

EC-T19 governs test-only evidence support, not an exported Kernel type or a
production definition behavior. An instrumented definition used to observe
retrieval must itself be checked before its observations support EC-T09. Its
constructor and direct-trait tests establish witness fidelity only. They cannot
claim the builder's once-per-setter result or arbitrary production-definition
purity. The actual builder consumers and source review separately establish
EC-T09. No private state or fake Kernel implementation supplies either claim.

Runtime tests do not prove compile-time establishment; compiler-only tests do
not prove semantic mappings. Positive controls must build/run against the actual
SDK before negative diagnostics can count. A missing SDK, toolchain or cache is
a prerequisite failure, never an intended API rejection. Full typed comparisons
retain the original Result; outer-field-only helpers cannot prove classification
identity. Messages/Debug are not parsed to infer semantic identity.

The mechanism has no runtime dependency, product catalogue, metadata registry,
driver, queue or sink. This contract supplies no production producer mapping,
Application integration, network delivery receipt, independent product/native
qualification or current release. Examples and public docs must match
the actual selected SDK before support is claimed.

## Compatibility and migration

This is a source-breaking revision to the unreleased candidate and the released
0.7.0 API. Existing immutable tags and historical release evidence remain intact.
Public Rust APIs have no binary/FFI/layout promise. Rebuild consumers against one
actual resolved implementing Kernel crate identity; matching names or versions
across different Cargo source selectors is not type-identity proof.

| Earlier surface | Revised replacement and obligation |
| --- | --- |
| Released ErrorProvenanceNamespace/Code and current ErrorOriginNamespace/Code | Import OriginNamespace/OriginCode only from `kernel_oss::error`; no aliases or public backing/forwarding module. |
| Current full-ARN runtime/static namespace constructors | Supply explicit scope and typed Origin; static uses concrete static fields. Reuse a finalized namespace by cloning it; as_str is not a raw parser input. |
| Current raw builder namespace | Pass a completed OriginNamespace plus code, or scope/Origin/code fallback. Disclose eager external construction versus deferred fallback validation timing. |
| Current24 roles/realization suffixes | Use the34 callable suffix-free role mappings. Review every old suffix-bearing meaning before mapping; do not collapse distinct assignments. GatewayEventHandler remains unavailable. |
| SignatureAlgorithm alias failure policy | Preserve System and empty-input InvalidInput. For other failures, declare the most-specific supported Kind justified by the established cause; use Unknown only under the declared opaque/unrecognized fallback. Update the old public Rustdoc restriction with that rule when the revised enum is implemented; alias/types and signing behavior remain unchanged. |
| Nine old Kind members | Retain InvalidInput/NotFound/PermissionDenied; adopt the other twelve selected categories. Retire ExceedsMax, BelowMin, Unexpected, GatewayError, UsecaseError and ProcessingFailure. Review real producer facts and consumer matches/projections; no universal substitution. |
| NI missing/nil System/ProcessingFailure | Revised System/InvalidInput, same exact messages/unclassified failures/non-nil success and original ordering. This is the local response builder mapping only; incoming Driver Errors pass unchanged. |
| Duplicate attachment System/ProcessingFailure | Revised System/FailedPrecondition, same exact message, unclassified rejection and original source preserved. |
| Released Descriptor/schema-version/current/origin container, derive and provenance accessor methods | Classification(namespace, code); no version/history container or replacement derivation. Explicit receiving translation owns a new meaning if required. |
| Direct constructors/public outer fields | Retain infallible unclassified construction and existing access/Display/equality behavior. |
| ErrorDefinition and optional dictionary | Preserve prepared retrieval, borrowed forwarding and no input bounds; no mandatory registry/dictionary. |

Changing an exhaustive public enum breaks downstream matches. Wildcard defaults
also need semantic review: new members must not silently become an old generic
wire category. Preserve existing safe public status/category/message and error
ownership unless the actual boundary owner approves its migration. No global
transport, disclosure or retry map is introduced by Kernel.

A real immutable implementing OSS input is required before proprietary facades
or other consumers adopt it. Forward the exact same types; add no duplicate enum,
validator or wrapper. Retained Test Framework outer assertions plus complete typed
Classification/Error comparisons may suffice; old provenance helpers are not
new-API evidence. No new framework release is mandatory merely by this contract.
A root-only dependency bump cannot unify an incompatible Application/Domain graph.
Source tests, Implementation Review, component acceptance, SDK recipe qualification,
product qualification and publication remain different claims.

## Design reference

The [typed Error origin design](design.md) explains the construction/storage and
ownership rationale, including the restricted classification-only translation.
This consumer contract owns public behavior; the design supplies no second API
or release, acceptance or qualification claim.
