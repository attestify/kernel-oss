# New Identity public-library consumer qualification

## Method and cases

Scope: kernel-new-identity-gw@0.1.0 as consumed by an external Rust client.
Method owner: Kernel OSS. Selected upstream obligations: the canonical consumer
contract revision 0.1.0, Construction, Invocation, Errors and Compatibility.
This is a project-scoped deterministic consumer procedure, not a new generic
qualification schema. The actual example and compiler fixture use the real library.
No Application runtime, production Driver, protocol or facade is qualified.

| Case | Target references | Procedure after approved implementation | Required observable result / preservation |
| --- | --- | --- | --- |
| NI-Q01 | NI-T03/07/15 | Run existing deterministic gateway_usecase_composition example against actual candidate | Exit success; existing exact identity and canonical email assertions pass; Gateway Response explicitly finalized then consumed. No production issuance claim. |
| NI-Q02 | NI-T01/02/03/10/11/13 | Build and execute the positive separate-crate fixture directly against the actual source path | Exact success/omission/nil/Debug assertions pass; no stdout/stderr; no source replacement types. |
| NI-Q03 | NI-T14/18 | Review commands/output/input identities and package contents with actual source/release availability | Evidence is bounded to this Rust library; retained API and actual availability wording truthful. No downstream adoption claim. |

Commands/procedures: `cargo run --example gateway_usecase_composition --locked
--offline`; prepare a separate temporary Cargo workspace under target/ with the
positive fixture and actual root path dependency, build offline, then execute the
binary directly and capture its exit/stdout/stderr. The compiler source test may
provide preparation mechanics; qualification records a separate actual run and
scope. Its independent temporary lock does not replace root locked verification.

Record actual source revision plus dirty/untracked input hashes, manifest/lock
identities, resolved dependency sources, rustc/cargo versions, host platform and
relevant configuration for each run. Conditions must match the approved source
scope; missing required constituent/output makes the affected claim inconclusive.
Do not equate code-test success with qualification or broaden this method to
Identity sequence synchronization/cancellation, facade identity or Application.

## Execution and results

Executed separately after the actual user component acceptance on 2026-10-23.
The earlier source-test runs are not reused as these executions. Governing method
is the three-case table above and kernel-new-identity-gw@0.1.0's approved consumer
contract. This record owns the procedure results and required qualification
acceptance; no new universal qualification vocabulary is introduced.

| Case | Actual execution and observations | Result | Evidence and limits |
| --- | --- | --- | --- |
| NI-Q01 | `cargo run --example gateway_usecase_composition --locked --offline` exited 0. The real marker returned a builder-finalized Response; the local teaching Usecase consumed `identity()`. Existing assertions verified exact `ULID::from_parts(1, 42)`, canonical `owner@example.com` and unchanged user identity. | Passed | Separate actual qualification run in linked output; no production issuance/Usecase-conformance/Driver claim. |
| NI-Q02 | A separate temporary workspace depended on the actual Kernel source path and built the existing positive public binary offline. Direct binary execution exited 0 with empty stdout/stderr. Its assertions verified exact nonzero payload, complete missing/nil Errors and absent provenance, redacted Debug and approved public trait bounds. | Passed | Generated manifest, independent lock and executable hashes retained; cleanup verified. The temporary lock is not root locked dependency evidence. |
| NI-Q03 | Before/after hashes matched all 34 accepted source inputs and five blueprint artifacts; seven retained files also equaled HEAD. Actual package listing included all five package artifacts and no delivery record. Consumer/index/catalog/README/changelog availability remained explicitly unreleased versus immutable 0.6.0. | Passed | Exact input references, tool/dependency output and package list retained. No facade/framework/Identity adoption, remote release or product qualification inferred. |

Actual command arguments, exit/stdout/stderr, generated binary/manifest/lock
identities and cleanup observations are in
[qualification verification output](evidence/09-qualification/rust-consumer/verification.json).
The input inventory is the existing [source identity record](components/NI-GW/verification.json),
whose hash is recorded in that output and whose 34 source/five package inputs
were rechecked unchanged before and after execution. Accepted component scope is
[the actual human decision](components/NI-GW/acceptance-record.md#acceptance-decision).
Source basis: HEAD `8b019e0066aec82b14cf47487b84ccddf78ea9e3` plus those uncommitted
inputs, not a newly published tag. Manifest/lock stay 0.6.0; Rust 1.98.1/Cargo
1.98.1 on aarch64-apple-darwin; `CARGO_INCREMENTAL=0`. No installation occurred.

The temporary qualification workspace is absent after cleanup. A transient
AppleDouble sidecar disappeared during initial cleanup; retry ignored only
FileNotFoundError and verified absence. Scenario results were retained from their
actual separate executions, not rerun or relabeled to hide that observation.
This host-filesystem cleanup observation changes no product requirement or result.

### Qualification-stage shared documentation review

Applied the exact committed [Consumer Interface Documentation Guide, Shared review
questions](https://github.com/attestify/attestify-engineering-standards/blob/f0b884af3e3a68218c8dafaddd8a244eba6532bf/5-templates/guides/consumer-interface-documentation-guide.md#shared-review-questions)
within the selected Rust-library scope, not an invented HTTP/CLI profile:

| Question | Actual scoped evidence |
| --- | --- |
| Authority | Public signatures, construction and Errors resolve to the accepted guide/blueprint, source identities and component acceptance. |
| Availability | Guide/index/catalog and Unreleased changelog distinguish working implementation from the unchanged 0.6.0 installation tag and document revision 0.1.0. |
| Inputs | Gateway is truly no-input; typed candidate construction is demonstrated at the actual builder interface; no dummy Request, parser or factory added. |
| Outcomes | Actual success, missing and nil construction results observed; unit/trait/Debug and uncertainty limits stated. Wrapper success is not issuance history, persistence or network delivery. |
| Consistency | Real imports/execution agree with guide and package contents; no help, transport schema, serializer or generated protocol binding exists in this scope. |
| Coverage | Three selected cases ran separately; broader source cases remain their own review evidence. Native generation/concurrency/cancellation and external composition are explicitly unqualified. |
| Safety and usability | Deterministic typed inputs, meaningful errors, no message/identifier printing, redacted diagnostics and explicit accessor; no credentials or external side effect. |
| Evidence | Actual boundary executions, exact accepted inputs/tool/dependency state, observed assertions/output and preservation are retained. Source tests are not substituted for these runs. |

## Qualification acceptance

**Accepted by the user on 2026-10-23 for NI-Q01, NI-Q02 and NI-Q03.**

Actual statement: the user's subsequent **“approved”**, after the fresh scoped
NI-Q01/02/03 review found no actionable gap and recommended accepting these
results and proceeding to final bounded closure. The previously presented
combined subject explicitly requested qualification acceptance and authorization
for fully-complete closure. This later approval accepts these actual results;
it is not reuse of the earlier component acceptance or implementation permission.

Exact subject: the three method/result rows above, executed on the accepted
kernel-new-identity-gw@0.1.0 scope at HEAD
`8b019e0066aec82b14cf47487b84ccddf78ea9e3` plus all 34 source/five package input
identities recorded by [the accepted source inventory](components/NI-GW/verification.json).
The actual [qualification output](evidence/09-qualification/rust-consumer/verification.json)
SHA-256 is `b913d58fc86cc445f6056b61e2acead2d7846b8f60eafb311e50036eb9093453`. Its execution date, commands, outputs, results and
input hashes are unchanged. Only historical approval-state labeling and
component-record navigation metadata were reconciled to their current owners;
those changes alter no execution evidence or accepted behavior.

Approval applicability was rechecked: all accepted source/package identities,
manifest/lock and tool/dependency basis remain matched. The fresh read-only
qualification review independently reproduced the procedures, including the
original generated manifest/lock hashes; it did not rewrite the actual runs.
No unresolved qualification finding or partial treatment remains in this slice.

Accepting authority: user in Kernel OSS qualification-owner capacity.
Acceptance date: 2026-10-23.
Qualification decision owner: this section only; other records reference it.
Closure is separately recorded at [10](10-closure.md). This qualification does
not establish production Driver/sequence/cancellation behavior, other platforms,
Application/facade/Identity adoption, release availability or publication authority.
