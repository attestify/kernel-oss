# Typed Error origin construction design

[Error consumer contract](README.md) · [Documentation index](../README.md)

## Availability and boundary

The unreleased Kernel OSS0.8.0 candidate implements the closed `Origin` enum,
`OriginNamespace`, `OriginCode`, fifteen Kinds and owned builder inputs described
by the [consumer contract](README.md). Released0.7.0 retains its earlier Error API.
No release, component acceptance, downstream adoption or product qualification
is claimed here.

This page explains construction, storage and ownership choices. The consumer
contract owns public behavior. Shared guidance and receiving-product adoption
retain their separate authorities; implementation of a role input does not
establish a consumer's architecture or semantic assignment.

`Origin` is raw input, not a validated namespace or classification. It may
hold an invalid contract field until complete namespace construction validates it.
`OriginNamespace` remains the complete privately held validated ARN:

```text
arn:error:<scope>:<role>:<contract>
```

`Classification` remains exactly a completed namespace/code pair. The enum adds
no origin/history field, source chain, occurrence audience/kind/message, callback
or metadata. The namespace, code and Classification remain imported from
`kernel_oss::error`. The public types are Origin, OriginCode and OriginNamespace; Error,
ErrorBuilder and ErrorDefinition keep their names. There is no public origin/
provenance backing module or new crate-root alias. The earlier ErrorOriginNamespace and ErrorOriginCode names are removed without
aliases. The consumer guide distinguishes the released and superseded profiles.

## Construction and identity

Product-owned definitions use their explicitly declared, fixed application name.
Reusable library-owned definitions use their explicitly declared, fixed owning
library/component name. The semantic owner records the scope with the vocabulary
in its existing governing contract before assignment; no new metadata key or
registry follows. A name such as `kernel-oss` is usable only if that contract
explicitly selects it, not because Cargo or a directory happens to use it.
The same definition retains that scope when reused by another application.
Never substitute the current caller, process, deployment, host or environment.

The consumer guide distinguishes the implemented fixed product/library scope
from the superseded raw-input profile. Existing
product scopes such as `user-application` remain unchanged. Choosing this design
neither assigns a real library's vocabulary nor classifies every Kernel Error.
A proposed change to an already assigned scope/role/contract/code requires its
actual semantic and compatibility assessment; a source move is not a rename.

The actual semantic owner assigns the contract ID under
[Assigning and preserving identity](README.md#assigning-and-preserving-identity).
The selected replacement profile uses only scope, enum-controlled role and
contract. It has no realization/implementation suffix for any role, including
adapters. A change of implementation alone does not change error meaning.
Different implementations use the same namespace/code for the same meaning;
a different meaning uses a distinct predefined code or actual owning contract.
Occurrence details belong in the ordinary audience-appropriate Error message.

The earlier raw-input profile had24 roles and required suffixes for three
adapter roles. The current typed profile removes those suffixes. Existing
suffix-bearing identities need semantic migration review before source adoption.
Do not silently strip a suffix or merge distinct meanings. Realization
Specifications still govern implementations and evidence; their IDs are not
fields in the new error name.

Validate scope and contract individually against
`[a-z][a-z0-9]*(?:-[a-z0-9]+)*` before joining. The closed enum supplies the role
literal. The complete namespace retains the whole 128-byte ASCII maximum, without
an independent 32-byte slug cap. No normalization, slugification or inferred field
is permitted. Reject colons inside scope/contract, including text attempting to
append `:realization:...`, before it can become a role or extra field.

Both runtime-with-unit-tests and completed compile-time-with-behavioral-tests
remain available establishment options. Runtime `Into<String>` collection is not
const establishment. One exhaustive compiled enum mapping supplies the role and
contract input to shared field validation and bounded assembly. No per-role
realization-required flag, second role table, production macro, dynamic registry,
metadata loader, I/O or hidden preparation is selected.

### Enum-only construction and `Into<String>`

The selected runtime constructor name is `try_new`, not `try_from_origin`.
Public namespace creation selects a controlled role through Origin and
supplies the explicit fixed scope. There are no public complete-ARN-string
construction and parsing routes, including the earlier suggested raw TryFrom.
The constructor writes the fixed `arn:error:` and role literal itself and validates
scope and contract fields before joining. Enum-only selection does
not make malformed fields valid or prove semantic ownership. No environment-based
prefix selection, registry, arbitrary role string or raw fallback is selected.

Runtime text collection uses `Into<String>`. A String can be moved into collection;
a string literal can be converted to owned text. Callers who retain an original
String may explicitly clone or supply a text reference; the API does not require
the `.as_str()` pattern as its normal call style. The completed runtime namespace
retains its own full text and no temporary caller borrow. Static finalized storage
may use a proven const-compatible representation; this chooses no memory layout.

The calling shape is:

```text
let origin = Origin::Gateway("find-user-gw");
let namespace = OriginNamespace::try_new("user-application", origin)?;
```

A generic enum input such as `Origin<T>` with runtime T: `Into<String>` is a
provider recommendation that permits both literals and owned Strings without an
explicit `.into()` at each simple variant. Its generic shape is the public contract. A concrete Gateway(String) enum variant instead
requires Gateway("find-user-gw".into()); an enum constructor does not implicitly
perform that conversion. No new wrapper type or constructor per role is required
by this recommendation.

An ordinary enum variant returns an enum value, not Result: placing `?` directly
after Origin::Gateway(...) is not validation. Validation belongs to the
fallible complete namespace constructor. OriginNamespace is already the
validated output, so applying Namespace::from to that same output adds nothing.
Infallible From cannot replace validation of raw scope/contract data.
The scope must be supplied or already established by the actual owning contract;
it is not inferred merely from Gateway("...").

The builder's namespace setter accepts only a completed OriginNamespace. It also
accepts scope plus Origin as a fallback namespace source and a separate failure
code. Namespace assembly for that route occurs in try_build. An explicit namespace
has precedence over fallback data. A prepared Classification/ErrorDefinition route
remains available; partial classification inputs fail while absent inputs remain
unclassified. The exact constructor and builder contract below owns those rules.
No raw namespace string or arbitrary role input may bypass enum selection.

This is an explicit source-breaking API narrowing. Earlier complete-string try_new,
try_new_static and raw builder call sites/teaching recipes must be inventoried and
migrated at their actual owners before adoption. Preserve historical positive and
negative evidence with its original source. Do not silently remove a required
runtime/compile-time capability, weaken tests or claim compatibility because the
old source still builds. No source or effective Standard is changed merely by selecting this design.
The consumer guide specifies the implemented candidate contract.

<a id="concrete-api-draft"></a>

## Concrete API

The enum-only role input, try_new name, runtime `Into<String>` direction and removal
of the realization suffix are selected. The generic signatures and typed builder boundary below describe this checkout. The runtime and compiled
paths establish the same namespace/code identity; neither is mandatory for every
consumer or definition.

### Closed enum input and public imports

Expose `Origin<T>` at kernel_oss::error::Origin alongside the existing
OriginNamespace, OriginCode, Classification, Error and builder imports. It is unvalidated role/
contract construction input. Each variant carries one contract-name value of T;
it carries no scope, occurrence fields, history or implementation identifier.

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

The ontology remains35 entries. This callable declaration has 34 cases;
GatewayEventHandler stays reserved until its new contract is adopted. Other role
additions retain their actual Standards-adoption prerequisites. There is no
catch-all/custom role or open prefix string. Constructors require no Clone, Debug,
Default, Send, Sync or formatting bound on the input type. A plain enum variant
returns data, not Result; validation occurs in namespace construction. Give the
input its own ordinary bounded module and applicable test companion, without
classifying raw input as an immutable Value Object or adding a blueprint per type.

### Namespace constructors

The public namespace surface has exactly these two constructors:

```text
pub fn try_new<S, T>(scope: S, origin: Origin<T>) -> Result<Self, Error>
where S: Into<String>, T: Into<String>;

pub const fn try_new_static(
    scope: &'static str, origin: Origin<&'static str>,
) -> Option<Self>;

pub fn as_str(&self) -> &str;
```

All roles, including GatewayAdapter, CliCommandAdapter and ServerRouteAdapter,
use that same input shape. There is no third argument, optional suffix, additional
constructor or hidden implementation field. Both supplied runtime text values
convert once during collection, and the finished namespace retains no caller
borrow. Scope and contract can use different text input types.

Runtime invalid scope, contract or complete length returns the existing
unclassified System/InvalidInput Error with exactly
`Error origin namespace is invalid.`. Echo no supplied input. Static construction
returns Some(complete namespace) or None for the same validity conditions, without
allocation or panic. A completed typed const/static initializer must reject None,
for example with expect, so invalid fixed input fails compilation. Calling the
const function at runtime is still a runtime operation. `Into<String>` is not a
bound on the const path. There is no field-specific diagnostic or new error kind.

Reject a realization suffix as extra namespace data. A colon in a field is invalid,
including one attempting to encode such a suffix. Do not accept complete-ARN
string constructors, raw From/TryFrom/FromStr/deserialization, public static helpers
or raw builder namespace input as routes around the closed enum. Code retains
its separate unchanged constructors and 1–64-byte grammar. No try_from_origin
alias or constructor per role is introduced.

### Finalized Value access and formatting

The finalized OriginNamespace and OriginCode have safe canonical public text,
so they retain the existing Kernel `Value` obligation. Both use `ValueType = str`;
`value()` borrows the same complete text as the retained `as_str()` accessor.
Their own `Display` and its blanket `ToString` preserve that text exactly for
runtime and static establishment, with no labels, quotes, added newline or text
transformation. Formatting does not validate, mutate or manufacture a Kernel Error;
it propagates formatter write failure. Debug remains distinct, and no additional
formatting-flag behavior is required. The existing `kernel_oss::values::Value`
interface suffices; no new trait, constructor, storage exposure or dependency is
needed. Classification keeps its named accessors rather than an invented scalar
representation; raw Origin remains input only.

### Private storage and const feasibility

Recommend one private 128-byte ASCII buffer with a length. Runtime and static
construction can fill the same completed representation; runtime input Strings
are consumed and need not be retained. as_str borrows the occupied validated bytes.
A single borrowed, const-compatible enum match supplies the role literal and
contract reference. Runtime ownership extraction consumes T separately; no
per-role suffix policy remains. Shared validation and bounded assembly reject
invalid input before exposing a complete namespace.

The tradeoff is a larger inline value and buffer copying during Clone. Runtime
`Into<String>` conversions can still allocate intermediate text. This is not a
zero-allocation or zero-copy runtime promise. Static assembly needs no heap;
there is no public memory-layout/FFI/binary-ABI promise. The actual implementation
must preserve Clone, Debug, Eq/PartialEq, immutability and exact runtime/static
text identity without unsafe code, production macros, new dependencies, public
storage, Copy/Default namespace or a new performance/benchmark requirement.
Code and Classification retain their bounded value representations. Error owns
its optional Classification through private boxed storage, keeping the ordinary
Error value small despite the inline namespace buffer. This changes no public
signature, field, equality, retrieval count or const Classification construction.
No inline Error storage, stable ABI or allocation-free classified occurrence is
promised; allocation failure is not converted into a new Kernel Error.

A generic const method consuming arbitrary T can require an unsupported destructor
operation. Borrowed mapping and the static constructor's concrete borrowed input
avoid assuming that operation is legal. Namespace experiments establish feasibility,
not a real SDK, Error mapping, builder or consumer qualification result.

### Five usage scenarios

These are SDK examples for the implemented suffix-free API. The names illustrate fixed contract
assignments; they do not approve a real product vocabulary. Each function below
uses these imports. The builder's namespace setter takes a validated namespace;
the definition setter keeps the existing `ErrorDefinition` behavior.

```rust
use kernel_oss::error::{
    Audience, Classification, Error, Origin, OriginCode, OriginNamespace, Kind,
};
```

The lookup scenarios mean a correctly configured required dependency currently
cannot serve, with no expired deadline or more-specific established cause. They
use System/Unavailable. The stored-record example instead means valid request
input encountering malformed/mismatched stored or dependency representation and
uses System/InvalidData. These facts are selected teaching contracts, not a
blanket GatewayError/Unexpected replacement. The [consumer contract](README.md)
owns the complete behavior.

#### 1. An ordinary Error without classification

Use this when no stable namespace/code is needed. There is no dictionary or
namespace construction requirement.

```rust
fn ordinary_lookup_failure() -> Error {
    Error::for_system(Kind::Unavailable, "User lookup is unavailable.")
}
```

Result: System / Unavailable / `User lookup is unavailable.`, with no Classification.

#### 2. Runtime preparation and occurrence details in the message

Prepare a fixed production definition through ordinary fallible runtime
construction. An owned String is accepted directly; no `.as_str()` is needed.
The occurrence can explain a backend in its message without changing identity.

```rust
fn prepare_lookup_definition() -> Result<Classification, Error> {
    let contract = String::from("find-user-gw");
    let namespace = OriginNamespace::try_new(
        "user-application",
        Origin::Gateway(contract),
    )?;
    Ok(Classification::new(
        namespace,
        OriginCode::try_new("lookup_failed")?,
    ))
}

fn runtime_lookup_failure(
    definition: &Classification,
    backend_label: &str,
) -> Result<Error, Error> {
    let mut message = String::from("User lookup is unavailable while reading ");
    message.push_str(backend_label);
    message.push('.');
    Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message(message)
        .classification(definition)
        .try_build()
}
```

For the illustrative label `PostgreSQL`, the message is
`User lookup is unavailable while reading PostgreSQL.`. Another implementation can have
a different explanatory message while retaining the same classification:

```text
namespace: arn:error:user-application:domain:gateway:find-user-gw
code: lookup_failed
```

Test the actual prepared production definition and its semantic mapping. Message
interpolation is occurrence data, not dynamic registration or identity discovery.
Use diagnostic labels safe for the selected audience; this example accesses no
backend, environment, request payload or native exception.

#### 3. The same definition established during compilation

This selects the other establishment option. The completed constant rejects an
invalid fixed namespace/code during compilation. Behavioral tests still verify
that the pair and occurrence mapping have the intended meaning.

```rust
const LOOKUP_FAILED: Classification = Classification::new(
    OriginNamespace::try_new_static(
        "user-application",
        Origin::Gateway("find-user-gw"),
    ).expect("the fixed Gateway namespace must be valid"),
    OriginCode::try_new_static("lookup_failed")
        .expect("the fixed lookup code must be valid"),
);

fn compiled_lookup_failure() -> Result<Error, Error> {
    Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .classification(&LOOKUP_FAILED)
        .try_build()
}
```

The namespace/code is identical to scenario 2. `classification` accepts the
prepared value through its existing definition interface; the caller does not
need `.error()`. A dictionary remains optional for either establishment option.

#### 4. An adapter-owned failure with no extra suffix

An adapter uses its enum role and actual governing contract identity. It uses
the same two-argument namespace constructor as other roles.

```rust
fn adapter_failure() -> Result<Error, Error> {
    let namespace = OriginNamespace::try_new(
        "user-application",
        Origin::GatewayAdapter("find-user-store-adapter"),
    )?;
    Error::builder()
        .system()
        .kind(Kind::InvalidData)
        .message("Stored user record could not be decoded.")
        .namespace(namespace)
        .code("invalid_stored_record")
        .try_build()
}
```

The illustrative result is:

```text
namespace: arn:error:user-application:gateway:adapter:find-user-store-adapter
code: invalid_stored_record
```

CLI command and Server route adapters follow the same rule using their respective
enum variants and actual command/route contract IDs. No implementation label or
suffix is required or permitted. If the failure has an existing Gateway meaning,
use that Gateway classification instead of inventing a new adapter meaning.

#### 5. An explicitly owned translation changes the current classification

Suppose the Usecase contract explicitly owns `user_lookup_unavailable` for
the same selected non-serving required-lookup path at its receiving boundary. Prepare that definition first, then
use the existing immutable clear/attach operations. This demonstrates classification
translation, not a new API, automatic per-layer rewriting or an origin history.

```rust
const USER_LOOKUP_UNAVAILABLE: Classification = Classification::new(
    OriginNamespace::try_new_static(
        "user-application",
        Origin::Usecase("find-user-uc"),
    ).expect("the fixed Usecase namespace must be valid"),
    OriginCode::try_new_static("user_lookup_unavailable")
        .expect("the fixed Usecase code must be valid"),
);

fn replace_matching_lookup_classification(source: &Error) -> Result<Error, Error> {
    // Match this contracted path using structured occurrence/definition fields.
    // Messages are occurrence text and are never parsed as the guard.
    if source.audience() != Audience::System
        || source.kind() != Kind::Unavailable
        || !source.has_classification(&LOOKUP_FAILED)
    {
        return Ok(source.clone());
    }
    source
        .without_classification()
        .try_with_attached_classification(USER_LOOKUP_UNAVAILABLE.clone())
}

```

The following is a **test-only verification example**, not consumer implementation.
Its assertions check the complete matching result, original preservation and
unmatched pass-through. The production-style helper above remains macro-free;
these assertions run only in the test context below.

```rust
#[cfg(test)]
#[test]
fn matching_lookup_translation() -> Result<(), Error> {
    let source = Error::for_system(Kind::Unavailable, "User lookup is unavailable.")
        .try_with_attached_classification(LOOKUP_FAILED.clone())?;
    let original = source.clone();
    let translated = replace_matching_lookup_classification(&source)?;
    let expected = Error::for_system(Kind::Unavailable, "User lookup is unavailable.")
        .try_with_attached_classification(USER_LOOKUP_UNAVAILABLE.clone())?;
    assert_eq!(translated, expected);
    assert_eq!(source, original);
    let unrelated = Error::for_system(Kind::NotFound, "Required record was not found.");
    assert_eq!(replace_matching_lookup_classification(&unrelated)?, unrelated);
    let unclassified = Error::for_system(Kind::Unavailable, "A different capability is unavailable.");
    assert_eq!(replace_matching_lookup_classification(&unclassified)?, unclassified);
    Ok(())
}
```

The returned Error has this new current pair:

```text
namespace: arn:error:user-application:domain:usecase:find-user-uc
code: user_lookup_unavailable
```

The helper explicitly checks the complete source pair and the declared
System/Unavailable path. Unclassified, different-pair, wrong-Kind or wrong-Audience
Errors pass through unchanged; it never classifies arbitrary Errors as unavailable. The source Error
remains unchanged; audience, kind and message are preserved in
the returned Error. Attach is attempted on the newly unclassified reconstruction,
not the still-classified source. There is no previous-classification field. If
the Usecase has no different approved meaning, pass through the original Error
unchanged. A change of implementation or a different diagnostic message alone
is not a reason to reclassify.

### Builder input and exact failure behavior

The selected builder accepts either a complete namespace or the parts needed to
construct one. Origin supplies the closed role and contract name. Scope supplies
the fixed application/library owner. OriginCode is the failure code paired with
the completed namespace; it is not a contract ID or a segment of namespace text.

The consuming setter signatures are:

```text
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

For example, the origin route is:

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

Verification must cover all classification-input presence combinations,
explicit namespace precedence in both setter orders (including invalid unused
fallback data), partial versus absent inputs, namespace-before-code failure,
last-wins per slot, prepared-input conflict/retrieval, input-lifetime independence
and independent pending-state clones. These are defined obligations, not current
execution results. Source tests, review, acceptance and facade binding each
require evidence for their actual source and dependency inputs.

### Migration and review boundaries

Removing the suffix is selected; do not ask that same decision again. The shorter names and builder fallback/optional-classification rules are selected.
The consumer contract fixes the public signatures. Actual source binding and
migration require their scoped source review; settled naming/input choices do
not themselves establish that evidence. OSS and Proprietary must use
the same actual contract and implementing dependency, without a duplicate parser,
enum or validator. A Proprietary dependency still pinned to0.7.0 supplies none of this
candidate API. No source compatibility, immutable input, release or qualification
is established by this design page.

The two suffix-specific methods were proposed but never exported, so withdrawing
them breaks no implemented call site. The earlier current SDK does accept suffix-
bearing identities and requires them for three adapter roles. Changing that
existing grammar does require actual call-site/definition/test migration. Inspect
each old namespace/code meaning before assigning its suffix-free replacement;
distinct old pairs must not silently collapse onto a different shared meaning.
Keep old input evidence tied to its source, not credited to the new profile.
Realization Specifications retain their implementation and evidence role without
providing namespace fields. Plan exact source/test/annotation/visibility changes
at the existing delivery/layout owners. Keep this design free of source inventories
or delivery backlinks. Source implementation, review, component acceptance,
qualification and publication remain separately governed activities.

## Role mapping and realization policy

The implemented typed API exposes34 callable cases from the35-entry ontology.
The earlier raw parser had24 forms. GatewayEventHandler remains reserved pending
its separate governing architecture contract and has no callable enum case.
A role identifies an existing semantic owner's responsibility; it grants no
permission to transfer ownership or introduce a new architecture component.
All callable cases use the same suffix-free namespace shape. Different languages,
packages, platforms and backends do not rename the same semantic failure.

| Input variant spelling | Exact role literal |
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
| `CliDriverConfiguration`  | `io:driver:cli:configuration` |
| `CliCommand` | `io:driver:cli:command` |
| `ServerDriver` | `io:driver:server` |
| `ServerDriverConfiguration`  | `io:driver:server:configuration` |
| `ServerRoute` | `io:driver:server:route` |
| `CliCommandAdapter` | `io:driver:cli:command:adapter` |
| `ServerRouteAdapter` | `io:driver:server:route:adapter` |
| `IoProtocol` | `io:protocol` |
| `ClientDriver` | `client:driver` |
| `ClientConfiguration` | `client:driver:configuration` |
| `Datastore` | `datastore` |
| `DatastoreConfiguration` | `datastore:configuration` |

### Gateway ownership: three scopes

Choose the role from the actual contract owner, not the number of implementation
files or the consumer importing a Kernel trait:

| Gateway contract scope | Error role | Extension treatment selected here |
| --- | --- | --- |
| One Usecase in one Domain | `domain:gateway` | `GatewayExtension` uses `domain:gateway:extension`. |
| Two or more Usecases in the same Domain | `domain:gateway` | Same Domain-owned role and extension form; the Gateway has its own shared Domain contract identity. |
| Foundational Gateway shared across Domains and actually governed by the Attestify Kernel | `kernel:gateway` | No Kernel Gateway extension role is selected in this change. |

The contract ID identifies the actual approved Gateway; sharing does not erase
that identity. Cross-Domain reuse must still satisfy stable semantics and the
Kernel promotion rules. A Domain Gateway does not become Kernel-owned because
it uses a shared Kernel base trait. KernelValue/KernelUsecase similarly identify
actual foundational Kernel obligations; these role names do not authorize moving
product workflow, orchestration, infrastructure or a narrower Domain contract into
Kernel. Generic `kernel` remains available for its other existing responsibilities.

### Event Handler alignment

`UsecaseEventHandler` replaces only the proposed variant spelling `EventHandler`;
its existing role literal stays `domain:event-handler`. Current Standards name
this exact semantic role and place the concrete Handler under its owning Usecase.
A Gateway used by such a Handler does not become the owner of the Event.

The requested `GatewayEventHandler` / `gateway:event-handler` is a **new
Gateway-owned event role**, not another spelling for the existing Handler. The
owner selected keeping it proposed pending its contract. Current Standards define
Usecase Event Handler as the only governed event-handler family and explicitly
defer Gateway-originated delivery. Before this role can be used, separately
select its governing contract and necessary Standard/requirements/blueprint
changes, defining actual ownership, input, delivery and failure behavior. This
page reserves the name; it creates no shared trait, blueprint family, event bus,
observer registry, permission or implemented parser entry. Ordinary Gateway
capability failures continue to use their actual existing owner.

### Seam extensions

The selected formal term is **extension** for secondary seam wrappers,
including selected authentication, logging or tracing concerns. Effective
Standards still call these wrappers decorators. Renaming that vocabulary must
preserve their current bounded responsibilities and be adopted prospectively;
a new error-name segment does not amend those Standards.

For now only these forms are selected:

- `GatewayExtension` -> `domain:gateway:extension` for a wrapper around a Domain-owned
  Gateway seam, whether its Gateway is Usecase-local or shared within the Domain.
- `UsecaseExtension` -> `domain:usecase:extension` for a Usecase wrapper.

`gateway:extension` is excluded from this selected list. No automatic alias or
scope inference chooses another string. A future shared/Kernel extension needs
its own explicit selection. The contract ID identifies the approved extension
contract that owns the added concern and failure meaning, or its approved
parent-owned bounded definition; do not invent a separate blueprint per wrapper.
The wrapped seam and its actual dependency relationships remain explicit.

Preserve the wrapped request/response/Error contract, execution variant and
sharing guarantees. Application composition selects and constructs the wrappers.
A wrapped Error normally passes through with its original Classification.
An extension role applies only to a distinct failure meaning that its approved
contract actually permits it to own. For example, a logging/tracing concern does
not replace the wrapped business result merely because it has its own namespace.
An authentication concern must obey the actual approved policy/failure contract;
this vocabulary selects no new denial behavior or short-circuit permission.
Business Event delivery remains separate from observability/secondary wrappers.

### Configuration ownership

Keep `application:configuration` for the Application-owned shared settings
contract: field meaning, permitted values/combinations, defaults and finalization.
Use the requested configuration forms only for meaning actually owned by the
corresponding I/O Driver, Client, Datastore or Gateway Driver contract:

| Proposed input spelling | Role | Owned meaning |
| --- | --- | --- |
| `CliDriverConfiguration` | `io:driver:cli:configuration` | CLI-owned startup source acquisition/decoding and CLI-specific configuration under its approved contract. |
| `ServerDriverConfiguration` | `io:driver:server:configuration` | Server-owned startup source acquisition/decoding and server-specific configuration under its approved contract. |
| `ClientConfiguration` | `client:driver:configuration` | Client-local configuration and validation owned by the reusable Client contract; no implicit product source discovery. |
| `DatastoreConfiguration` | `datastore:configuration` | Configuration or operating conditions owned by the stored-data/evolution contract or its selected realization; access-client settings keep their actual Driver/Client owner. |
| `GatewayDriverConfiguration` | `gateway:driver:configuration` | Gateway Driver-owned resource/adapter construction settings and their bounded validation; no change to Domain Gateway meaning or Application composition. |

For example, malformed numeric text at the I/O startup bridge is a source-decoding
failure; a syntactically valid value prohibited by the shared Application settings
contract is `application:configuration`. File/environment/flag precedence and
missing-versus-malformed behavior remain with the selected I/O contract. A CLI
command request error is not automatically startup configuration. Application
finalization/composition does not silently rediscover ambient sources or leak
secrets into diagnostics. A reusable source reader keeps its real owner.

Recommendation, not a new architecture rule: do not add Usecase-configuration or
core Domain/Kernel Gateway-configuration error roles without an actual governed meaning
that cannot be represented by the existing owner. Usecases do not load startup
configuration and their retained state is limited to the allowed governed seam
references. Application registration may resolve configuration without moving that
contract or a configuration object into the core Usecase.

Gateway builders can receive configuration and must reject invalid supplied input
through their actual bounded construction contract when necessary. That permission
does not create an independent configuration seam. A shared settings failure keeps
its Application owner. A Gateway Driver configuration rejection uses the proposed
gateway:driver:configuration role once adopted; Client-owned configuration uses
client:driver:configuration. Datastore-owned settings/operating prerequisites use
datastore:configuration, without reclassifying every database connection option
as stored-data meaning. Operation-time Driver/adapter failures retain their actual
existing owner; a core Gateway-owned invariant retains the Domain or Kernel
Gateway role. GatewayDriverConfiguration is distinct from core Gateway configuration.
Preserve the existing resource/state and dependency rules.

A PostgreSQL-specific example illustrates the boundary without making that engine
mandatory: settings required by an approved Datastore realization belong to that
Datastore contract; a connection pool option can instead belong to its Client or
Gateway Driver constructor. The actual owner, not the fact that both concern a
database, determines the classification. Native SQLSTATEs are not Kernel Errors
until an actual governed boundary maps them. None of these roles requires a new
configuration component, separate blueprint, runtime framework, implicit source
loading or Error translation.

## Illustrative use

The following is explanatory notation for the implemented input and completed
text. Public constructor signatures remain in the consumer contract:

```text
fixed application scope: user-application
selected construction input: Origin::Usecase("find-user-uc")
role + contract rendering: domain:usecase:find-user-uc
complete validated namespace: arn:error:user-application:domain:usecase:find-user-uc
```

A caller supplies scope separately and obtains a complete validated
OriginNamespace before composing Classification with a valid OriginCode.
Formatting the enum's role/contract portion alone is insufficient. A malformed
contract passed to an enum variant remains invalid even if string concatenation
could produce a syntactically different ARN. No convenience API bypasses the
completed namespace invariant.

One isolated completed Classification needs no dictionary. Optional runtime
semantic-owner dictionaries still prepare their complete set fallibly, with
ordinary behavioral tests. Compiled dictionaries still establish completed typed
const/static definitions and require both compiler and behavioral mapping tests.
The existing ErrorDefinition prepared-value retrieval, builder's one collection-time
retrieval/owned result, required occurrence fields, pairing/error precedence,
last-wins slots, direct unclassified construction and immutable reconstruction
remain unchanged. A suitable existing Error passes through unchanged. Typed origin
input supplies no automatic occurrence message or failure translation.

## Coverage and role selection

This is an error-owning responsibility vocabulary, not an assertion that all35
rows are different seam families. Usecases, Gateways, Usecase Event Handlers,
Logger and HealthCheck are distinct governed seams. Configuration, composition,
registration and runtime identify bounded responsibilities or phases under their
actual owner. A new error-name segment does not create another software seam,
component, blueprint family or service. This design retains35 ontology entries.

Apply the following order to a new failure meaning:

1. Decide whether classification is needed at all. Direct unclassified Errors
   remain valid. Preserve a suitable incoming Error and its Classification.
2. Identify the exact contract that owns the meaning. The detector, caller,
   imported Kernel base trait and file/package location do not establish it.
3. Select the applicable responsibility of that owner. Use a selected specific
   form, such as GatewayDriverConfiguration, for that contract's configuration
   failures; keep operation failures under their actual operational contract.
   Do not publish the same assigned meaning under a generic and specific form
   as automatic aliases. Generic Kernel covers its other approved responsibilities.
   If responsibility remains ambiguous, resolve its governing assignment first.
4. Take the actual contract ID, or the declared parent ID for parent-owned support,
   through the existing identity rules. A Driver package with several adapters is
   not automatically one contract. Shared configuration must identify its real
   governing parent; never borrow the first adapter ID or invent an umbrella
   blueprint. Helpers under the same role/contract use distinct fixed codes.
5. Use the fixed declared product or library scope above. The error namespace
   ends at the contract ID for every role. A Realization Specification still
   describes implementation/evidence; it contributes no extra namespace segment.
6. Establish the complete namespace/code through the selected runtime or compiled
   path and verify its actual meaning/mapping. A well-formed string alone proves
   neither ownership nor correct failure translation. Keep assignments stable.

### Existing operational seams

Logger and HealthCheck need explicit guidance but do not require new role strings
for coverage. Preserve their distinct contracts instead of calling either a Gateway.

| Responsibility | Selected treatment | Illustrative case and boundary |
| --- | --- | --- |
| Foundational Kernel Logger fault meaning | `kernel`, with the actual Logger contract ID | A common Logger construction failure, if its contract assigns one, uses the fixed Kernel/library scope. A provider's native delivery failure instead retains that provider's actual contract and required diagnostic-only policy. |
| Shared HealthCheck SDK behavior | Actual Application responsibility | An SDK-owned execution error uses its Application contract. A legitimate Unavailable response is not automatically an Error. |
| Specific operational assertion | Its actual I/O or other assertion owner | Failure to read an operational marker uses the marker/check contract, not the HealthCheck base trait or a business Gateway by analogy. |
| Health registration | `application:registration` for an owned registration failure | Duplicate/missing registration is distinct from a negative health observation. |
| Readiness/admission policy | `application:runtime` for an owned runtime failure | A runtime refusal to admit work is not itself a new HealthCheck result or permission to run checks during every business invocation. |

A logging/tracing extension preserves the wrapped response or Error under its
actual contract. It does not gain ownership of that Error because it observed it.
An authentication/authorization decision keeps its actual policy owner; source
credential parsing, Domain policy, Driver-provided facts and optional Application
concerns are different responsibilities. No additional security namespace family
or policy change is selected by this guidance.

### Coverage without additional roles

| Existing concept | Governing treatment and example |
| --- | --- |
| Queue consumer, scheduled handler or other non-CLI/server entry | Its actual `io:driver`/Protocol contract; do not label it a CLI command or invent a Worker family merely to name an error. |
| Entity or Strategy | Actual Kernel, Domain Kernel or approved parent contract; source-category membership creates no independent namespace. |
| Parent-owned Request, Response or ordinary message | Owning seam/Protocol identity; a dedicated Event Value retains its actual independent Value contract when required. |
| Resource acquisition, use and release | Actual construction, Driver, Client or runtime contract; no universal resource/error family or guarantee follows. |
| JSON/TOML/gRPC binding | Actual I/O/Gateway Protocol and genuinely owned realization; serialization technology is not another architecture role. |
| Operating asset, source test or evidence record | Actual governed behavior, if it emits a classified Error; existence of the file allocates no production vocabulary. |

### Per-role explanations and namespace examples

Each row below explains one of the35 ontology forms and gives one expected
namespace text plus an illustrative code. These are teaching identities selected
only for this table, not assignments to real contracts or evidence of executed constructor examples. Product rows use fixed `example-app`;
Kernel rows use fixed library `example-kernel`; reusable Client/Protocol rows use
their stated fixed component scopes. Contract slugs name the illustrative semantic
owners, not source filenames. Adapters follow the same suffix-free form. GatewayEventHandler remains reserved, with no
positive executable recipe until its governing contract is adopted. Illustrative
codes describe assumptions of these teaching contracts, not additional required
failures. KernelUsecase names a foundational contract obligation; the example
creates no Kernel business workflow or base-trait input validator.

| Input variant | Responsibility / exclusion | Expected namespace text | Illustrative code |
| --- | --- | --- | --- |
| `Kernel` | Other approved foundational Kernel fault meaning; no product workflow | `arn:error:example-kernel:kernel:error-core` | `attachment_present` |
| `KernelValue` | Foundational Kernel Value invariant; no Domain-specific Value meaning | `arn:error:example-kernel:kernel:value:bounded-identifier` | `invalid_identifier` |
| `KernelGateway` | Kernel-owned shared capability contract; no provider-native leakage | `arn:error:example-kernel:kernel:gateway:identity-provider-gw` | `identity_unavailable` |
| `KernelUsecase` | Shared foundational execution-contract obligation; no product orchestration | `arn:error:example-kernel:kernel:usecase:execution-contract` | `invalid_execution_input` |
| `DomainKernel` | Domain-owned shared definition; a Kernel import alone grants no ownership | `arn:error:example-app:domain:kernel:catalog-kernel` | `invalid_catalog_identity` |
| `Usecase` | Owned Domain execution outcome; no transport/bootstrap failure | `arn:error:example-app:domain:usecase:find-user-uc` | `lookup_failed` |
| `Gateway` | Domain capability failure, local to one Usecase or shared within that Domain | `arn:error:example-app:domain:gateway:find-user-gw` | `lookup_failed` |
| `Value` | Separately governed Domain Value invariant; parent-owned support keeps its parent | `arn:error:example-app:domain:value:order-quantity` | `out_of_range` |
| `UsecaseEventHandler` | Delivery of a contracted parent-Usecase fact; no logging/event bus | `arn:error:example-app:domain:event-handler:user-found-handler` | `delivery_failed` |
| `Application` | Application-boundary obligation outside a more specific selected responsibility | `arn:error:example-app:application:example-application` | `context_missing` |
| `ApplicationConfiguration` | Shared setting meaning/defaults/finalization; no source decoding | `arn:error:example-app:application:configuration:example-application` | `invalid_shared_setting` |
| `ApplicationComposition` | Owned graph assembly invariant; preserve returned dependency errors | `arn:error:example-app:application:composition:example-application` | `incompatible_binding` |
| `ApplicationRegistration` | Owned capability registration/lookup rule; no business execution | `arn:error:example-app:application:registration:example-application` | `duplicate_registration` |
| `ApplicationRuntime` | Owned readiness/admission/work/release policy; no health assertion inference | `arn:error:example-app:application:runtime:example-application` | `admission_unavailable` |
| `GatewayDriver` | Owned infrastructure adaptation contract; no Domain policy conclusion | `arn:error:example-app:gateway:driver:user-store-driver` | `operation_failed` |
| `GatewayDriverConfiguration` | Driver-owned construction settings; no borrowed adapter/package identity | `arn:error:example-app:gateway:driver:configuration:user-store-driver` | `invalid_driver_option` |
| `GatewayAdapter` | Adapter-owned adaptation failure; Domain faults keep Domain identity | `arn:error:example-app:gateway:adapter:find-user-store-adapter` | `unsupported_native_result` |
| `GatewayProtocol` | External representation/serialization contract shared by Drivers | `arn:error:example-gateway-protocol:gateway:protocol:user-document-protocol` | `invalid_document` |
| `GatewayEventHandler` | Reserved Gateway-owned delivery role; new contract still required | `arn:error:example-app:gateway:event-handler:gateway-event-handler` | `delivery_failed` |
| `GatewayExtension` | Distinct approved concern around a Domain Gateway; preserve wrapped failures | `arn:error:example-app:domain:gateway:extension:gateway-advice` | `concern_failed` |
| `UsecaseExtension` | Distinct approved concern around a Usecase; preserve business outcome | `arn:error:example-app:domain:usecase:extension:usecase-advice` | `concern_failed` |
| `IoDriver` | Generic inbound runtime/transport boundary, including non-CLI/server cases | `arn:error:example-app:io:driver:scheduled-entry` | `dispatch_failed` |
| `CliDriver` | CLI bootstrap/transport obligation; no Application composition transfer | `arn:error:example-app:io:driver:cli:example-cli` | `startup_failed` |
| `CliDriverConfiguration` | CLI source acquisition/decoding or actual CLI-only setting | `arn:error:example-app:io:driver:cli:configuration:example-cli` | `invalid_source_text` |
| `CliCommand` | Named command boundary parsing/dispatch; no direct Domain invocation | `arn:error:example-app:io:driver:cli:command:find-user-command` | `invalid_argument` |
| `ServerDriver` | Server startup/hosting boundary; no Domain capability ownership | `arn:error:example-app:io:driver:server:example-server` | `listener_failed` |
| `ServerDriverConfiguration` | Server source acquisition/decoding or actual server-only setting | `arn:error:example-app:io:driver:server:configuration:example-server` | `invalid_source_text` |
| `ServerRoute` | Named route admission/translation/output; no transport-derived policy meaning | `arn:error:example-app:io:driver:server:route:find-user-route` | `invalid_request` |
| `CliCommandAdapter` | Command-owned adaptation failure; keep command contract ID | `arn:error:example-app:io:driver:cli:command:adapter:find-user-command` | `encoding_failed` |
| `ServerRouteAdapter` | Route-owned adaptation failure; keep route contract ID | `arn:error:example-app:io:driver:server:route:adapter:find-user-route` | `encoding_failed` |
| `IoProtocol` | Caller-facing message contract independent of consuming Driver identities | `arn:error:example-io-protocol:io:protocol:user-message-protocol` | `invalid_message` |
| `ClientDriver` | Reusable external-caller contract; no server/Domain behavior ownership | `arn:error:example-client:client:driver:example-client` | `communication_failed` |
| `ClientConfiguration` | Client-owned connection/authentication settings; no implicit product discovery | `arn:error:example-client:client:driver:configuration:example-client` | `invalid_client_option` |
| `Datastore` | Stored-data/evolution obligation; native SQLSTATE is not automatically Kernel Error | `arn:error:example-app:datastore:user-store` | `unsupported_store_state` |
| `DatastoreConfiguration` | Datastore-owned realization/operating prerequisite; no automatic pool-option ownership | `arn:error:example-app:datastore:configuration:user-store` | `required_setting_missing` |

### Rust specification and realization-example requirements

The shared Rust Error guidance must eventually pair each role explanation with a
worked construction example using the actual selected public API, exact expected
namespace/code, occurrence Audience/Kind/message and failure handling. Cover the
selected enum-based runtime and completed const/static paths without forcing a
dictionary for an isolated value; attribute old raw recipes to their actual source. Dictionary
examples exercise real production definitions through ErrorDefinition; builder
examples preserve one retrieval, owned results and all existing precedence rules.
No production macros or invented helper signatures are selected by this requirement.

The typed Origin API is implemented in this checkout. The table is illustrative
identity notation, not35 executed consumer recipes or adoption of every role
contract by a product. Each consumer must select its actual semantic ownership. GatewayEventHandler requires its new
architecture contract first. Earlier full-ARN examples remain only as explicitly attributed historical SDK
evidence; positive current construction uses the selected enum
profile. This table alone supplies no35-example execution or typed-static evidence.

Shared language guidance teaches the catalog once. An applicable component Rust
Realization Specification records only its actual selected scope/role/contract/
code mappings, errors, dependencies and verification, linked to that
catalog. Do not copy35 examples into every component or create a specification,
component or blueprint for each enum variant. Source tests, source-realization
review, component acceptance and composed qualification retain their own owners.

## Validation and preservation criteria

These are required verification obligations; this table is not an execution record.
The current exact errors remain the namespace System/InvalidInput rejection
`Error origin namespace is invalid.` and the independently validated code rejection
`Error origin code is invalid.`; failures are unclassified and echo no input.
The consumer contract specifies the typed entry points, exact return types,
builder boundary and finalization order. No new failure category or diagnostic
is implied by these implementation choices.
No field-specific namespace diagnostic or extra invalid-field category is selected.

| Case | Required result or evidence |
| --- | --- |
| Fixed Usecase example | Complete exact ARN above, preserved without normalization; actual code/Classifications compare with the independently assigned expected identity, without requiring a raw construction API. |
| Current 24 and proposed 35 role mappings | The current enum-based runtime/static paths agree on each callable role literal with the same suffix-free shape, including prefix-overlapping roles. GatewayEventHandler remains blocked on its governing contract. |
| Adapter namespaces | All three adapter roles accept valid scope/contract through the same two-argument constructors, without a suffix. |
| Former suffix input | Reject `:realization:<id>` as extra data or colon injection in every role; no suffix-specific constructor or hidden field is exposed. |
| Invalid individual fields | Reject empty, uppercase, whitespace, non-ASCII, leading/trailing/doubled hyphens and invalid digits/slugs in scope or contract. Preserve allowed digit placement. |
| Colon reinterpretation | Reject `find:user`, `x:realization:y`, extra fields or a role-like string inside any field before joining; never reinterpret it as a different role or contract. |
| Whole128/129-byte boundary | Accept an otherwise valid 128-byte namespace; reject 129 bytes after composition. No independent 32-byte slug cap. |
| Enum-only runtime/static agreement | Same assigned identity and complete text across supported establishment paths. For finalized Namespace/Code, existing Value/value() and as_str() borrow the same canonical str; own Display/blanket ToString preserve its exact text, leave values unchanged and propagate formatter write failure. Include valid Code1/64-byte and Namespace128-byte cases. New public constructors, builders, parsing traits and static helpers provide no complete-ARN-string or arbitrary-role bypass. Historical raw API evidence stays tied to its old source. |
| Compile-time establishment | Valid complete const/static values compile; intended invalid fixed values fail during initialization. Runtime formatter tests alone are insufficient. |
| Fixed scope reuse | Reuse a classified library definition from two Applications without rewriting its namespace/code. Explicitly selected product/library scopes validate as fixed slugs; reject field injection, missing assignment and caller/environment-derived scope. An actual authority transfer requires migration review, not a hidden alias. |
| Operational/phase coverage | Verify Logger versus logging wrapper, observation versus registration/admission, and configuration source versus shared validation/provider settings against their actual contract. No extra role or policy is inferred. |
| `Into<String>` collection | Literal and owned String inputs work through the selected enum-based runtime path. Owned input can move; the complete result outlives temporary inputs. A generic input-only enum is not a const Namespace proof. No implicit String-variant conversion or fallible plain-enum-variant claim. |
| Optional dictionary behavior | Test both fixed teaching mappings and prepared-entry retrieval using the real Kernel types; no copied validator or fake SDK. |
| Ownership and new names | Usecase-local/Domain-shared Gateways keep domain:gateway; Kernel-governed shared Gateways use kernel:gateway. Existing Usecase Handler ownership is unchanged. Extension/I/O/Client/Datastore/Gateway Driver configuration names do not transfer business, startup, access or failure authority; verify wrapped-Error preservation and missing/malformed/shared-setting/native-option distinctions. |
| Existing occurrence behavior | Preserve complete Error equality, prepared-input conflicts, explicit namespace precedence, origin fallback and absent/partial handling, the specified finalization order and both namespace-validation timings; preserve attach/clear and Gateway/Handler pass-through. |
| Unavailable/private surfaces | Test actual root imports and intended old-name/module/privacy failures; do not reintroduce a compatibility shim or a public private-parser route. |

## Acceptance and consumer boundaries

The typed constructors, builder and selected producer/teaching mappings are
implemented in the local unreleased candidate. Source-realization review,
component acceptance, SDK/facade recipe qualification, receiving adoption and
publication remain separate. An actual immutable implementing OSS input is
required for proprietary adoption; the local manifest version is insufficient.
GatewayEventHandler remains reserved pending its separate architecture contract.
No namespace role creates a new component or transfers a consumer's authority.

## Selected fixed-failure reconciliation

The revised consumer contract selects System/InvalidInput for the New Identity
Response builder's missing and nil candidates, preserving each exact existing
message and unclassified rejection, with no finalized Response. Correct candidate
rejection does not demonstrate a broken finalized-value guarantee. Duplicate
Classification attachment selects System/FailedPrecondition with the same exact
message, an unclassified rejection and the original Error unchanged.

These selected semantic migrations are implemented in this checkout. Existing
immutable releases retain their earlier behavior. Implementation alone establishes
no component acceptance, downstream adoption or release. The consumer contract is the sole public behavior
owner; this section explains the rationale without duplicating approval records.
