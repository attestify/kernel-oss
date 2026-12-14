# Attestify Kernel OSS

`kernel_oss` is the open-source Rust foundation shared by Attestify libraries
and applications. It provides deterministic value objects, bounded errors,
entity roles, and synchronous and asynchronous use-case and gateway seams.

The crate owns foundational behavior only. It performs no product workflow,
network, database, filesystem, or runtime orchestration.

## Add the crate

Kernel OSS releases are immutable signed Git tags. Use **0.7.0**:

```toml
[dependencies]
kernel_oss = { git = "https://github.com/attestify/kernel-oss.git", tag = "0.7.0" }
```

Version 0.7.0 changes the New Identity Gateway markers to return a finalized
`NewIdentityResponse` containing a non-nil ULID. Implementations and callers
must migrate from the bare-ULID result. It retains operational logging from
0.6.0, typed Usecase Event Handlers from 0.5.0 and bounded Error provenance
from 0.4.0. See the [0.7.0 changelog](CHANGELOG.md#070--2026-10-26) for
compatibility and migration.

The current source checkout is the **unreleased 0.8.0 candidate**. It replaces
0.7.0 Error provenance with optional Classification and adds ErrorDefinition and
ErrorBuilder. The Error examples and catalog below describe that candidate;
installing tag `0.7.0` does not provide those APIs. Keep that released tag pinned
until an actual replacement release is published and verified. See the
[Error contract and migration](docs/error/README.md#availability-and-effectivity),
for the current typed Origin/fifteen-Kind API and breaking migration. This
implemented candidate is not supplied by a released tag.

## Main capabilities

- `error::Error` with bounded audience/kind and optional immutable Classification;
  direct constructors plus optional `ErrorBuilder` in the unreleased 0.8.0 candidate
- reusable value objects and the `values::Value` role
- `entity::Entity` and `response::ResponseFuture`
- synchronous and asynchronous use-case roles
- synchronous and asynchronous gateway roles and kernel gateway markers
- typed synchronous Usecase Event Handler delivery and an explicitly selected no-op
- synchronous operational logging through `logging::Logger` and explicit
  `logging::NoOpLogger` (introduced in 0.6.0)
- `values::text::NfcText`, backed by the shared private Unicode 17 NFC engine
- `values::uri::url::URL`, a dependency-free immutable WHATWG URL value
- specification values including redacted `RepositoryLink`

Use the [Kernel catalog](docs/kernel-catalog.md) before creating a new shared
type or seam.

## Quick start

Parse, inspect, resolve, and immutably update a URL:

```rust
use kernel_oss::values::uri::url::URL;

let base = URL::try_new("https://example.test/a/?one=1")
    .expect("the example URL is valid");
let resolved = base
    .try_resolve("../b")
    .expect("the relative reference resolves");
let updated = resolved
    .mutator()
    .query(Some("two=2"))
    .try_mutate()
    .expect("the component replacement is valid");

assert_eq!(updated.scheme(), "https");
assert_eq!(updated.host(), Some("example.test"));
assert_eq!(updated.query_pairs(), &[("two".to_owned(), "2".to_owned())]);
```

Hold text in canonical NFC form:

```rust
use kernel_oss::values::Value;
use kernel_oss::values::text::NfcText;

let text = NfcText::new("e\u{301}");
assert_eq!(text.value(), "é");
```

For the unreleased 0.8.0 candidate, construct an unclassified Error directly or
collect a classified occurrence with the optional builder. A prepared
Classification or semantic-owner dictionary is optional; this example uses the
typed scope/Origin/code fallback. It is not a tag 0.7.0 recipe:

```rust
use kernel_oss::error::{Error, Kind, Origin};

fn main() -> Result<(), Error> {
    let plain = Error::for_system(Kind::Unavailable, "User lookup is unavailable.");
    assert!(plain.classification().is_none());
    let classified = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .scope("user-application")
        .origin(Origin::Gateway("find-user-gw"))
        .code("lookup_failed")
        .try_build()?;
    assert!(classified.classification().is_some());
    assert_eq!(classified.without_classification(), plain);
    Ok(())
}
```

See the [Error contract](docs/error/README.md) for runtime/static definitions,
exact validation and failure precedence, optional dictionaries, reconstruction
and the breaking migration from 0.7.0.

## Shared seams

Use cases:

- `usecase::VoidUseCase`
- `usecase::UseCase`
- `usecase::AsyncVoidUseCase`
- `usecase::AsyncUseCase`

Gateways:

- `gateway::VoidGateway`
- `gateway::Gateway`
- `gateway::AsyncVoidGateway`
- `gateway::AsyncGateway`

Gateway markers include new identity, current UTC timestamp, directory-path
retrieval and file-data retrieval. The log-entry writing Gateways remain
compatibility APIs. New operational logging uses `logging::Logger` with
`info`, `warn` and `error`; `logging::NoOpLogger` explicitly discards messages.
These operational logging APIs are introduced in 0.6.0. See the
[logging contract](docs/logging/README.md) for construction, safety
and migration, and the [Kernel catalog](docs/kernel-catalog.md) for compatibility
paths.

The New Identity Gateway markers return an owned `NewIdentityResponse` starting
in 0.7.0; the earlier 0.6.0 markers return bare ULID.
See the [New Identity contract](docs/gateway/new_identity/README.md) for exact
construction, boundaries and the breaking migration.

Typed delivery uses `usecase_event_handler::UsecaseEventHandler` and
`usecase_event_handler::NoOpUsecaseEventHandler`. Domain markers fix the
finalized input and own permitted no-op bindings. Application selects and
injects the Handler explicitly. No-op success does not establish output;
required delivery cannot use a no-op. See the
[Handler contract](docs/kernel-catalog.md#usecase-event-handler) for exact bounds
and construction behavior.

## Security and data handling

`URL::value()` returns the complete canonical URL and can contain credentials,
query data, and a fragment. Treat it as sensitive. `URL` has redacted `Debug`
and intentionally has no `Display`. `RepositoryLink` also redacts `Display` and
`Debug`.

`NfcText` and the URL engine expose no public normalizer, parser engine, IDNA
engine, generated table, or mutable internal state. Public Rust APIs are source
contracts; the crate makes no stable memory-layout, FFI, or binary-ABI promise.

Error Classification is bounded semantic identity, not a metadata channel. The
candidate carries at most one namespace/code pair, with no version/current/origin
history, native diagnostics, source chain, arbitrary metadata or callback. Its
namespace uses typed Origin input and the exact suffix-free error ARN grammar; its code is bounded ASCII.
It is never derived from product payload or native diagnostic text. `Error`
retains complete equality and intentionally has no `Hash`.

`Error::new`, `Error::for_user` and `Error::for_system` remain infallible direct
constructors and start unclassified. The optional builder requires audience,
kind and message presence and accepts a validated namespace/code pair, scope/Origin/code fallback or one prepared definition.
Attachment/clearing reconstruct a separate Error; an already suitable Error
passes through unchanged. See the [Error contract](docs/error/README.md) for
exact bounds and errors. The released 0.7.0 representation remains historical.

## Architecture and reference documentation

- [Documentation index](docs/README.md): consumer guides and the library
  documentation convention
- [Kernel catalog](docs/kernel-catalog.md): reusable types, seams, and
  compatibility paths
- [Error Classification](docs/error/README.md): candidate public contract, optional
  construction and migration from released 0.7.0
- [New Identity Gateway](docs/gateway/new_identity/README.md): owned Response and
  builder, construction and migration from the pre-0.7.0 API
- [Operational logging](docs/logging/README.md): synchronous Logger, explicit no-op,
  concrete implementation obligations and legacy migration
- [URL value and architecture](docs/values/uri/url/README.md): public contract, resolution,
  mutation, security, and private engine composition
- [NFC text](docs/values/text/README.md): canonical text behavior, shared normalization,
  and Unicode custody
- [Test architecture](docs/testing.md): unit, private-conformance, integration,
  fixture, and generator boundaries
- [README standard](docs/readme-standard.md): required structure and content
  rules for this README
- [Changelog](CHANGELOG.md): release history, compatibility notes and
  migration guidance, including the candidate Error Classification break and
  historical 0.4.0 provenance transition
- Rustdoc: generated API reference from the public source documentation

## Examples

Run checked examples from the repository root:

```text
cargo run --example value_object_and_entity
cargo run --example gateway_usecase_composition
cargo run --example async_gateway_usecase_composition
cargo run --example unit_success_payload
cargo run --example error_origin
```

## Verification

`make ci` is a fast contributor check (format check, lint and tests), not the
full release baseline. It does not edit source to repair formatting. Use
`make fmt` when you intend to apply formatting. For locked offline contributor
checks, run `make ci CARGO_FLAGS="--locked --offline"`.

Run the full baseline below before a release, plus the area-specific checks
described in [Test architecture](docs/testing.md):

```text
cargo fmt --all --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --all-targets --locked --offline
cargo test --doc --locked --offline
cargo check --examples --locked --offline
cargo build --release --locked --offline
```

The repository also contains deterministic offline generators and conformance
fixtures for NFC, URL, and IDNA. Their source and license custody is documented
in `tests/data/`, the owning `tools/**/data/` directories, and
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Versioning and license

Pre-1.0 minor releases may contain breaking public Rust API changes. Pin an
immutable signed release tag and rebuild consumers when upgrading.

Kernel OSS is distributed under the repository [license](LICENSE). Retained
third-party notices and license texts are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
