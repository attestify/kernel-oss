# New Identity component inventory

Owner: Work Package sections 3/7. Coordinates: paths below are repository-relative.
Only NI-GW is an independently governed OSS implementation/review component.
Retained foundations are inspected dependencies, not new components or change tasks.

| Artifact ID | Artifact/classification | Architectural owner | Parent | Governing treatment | Governing identity | Component | Scope/next action |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NI-A01 | Gateway seam (sync/async one capability) | Attestify Kernel OSS | root | identified Attestify Kernel documentation | kernel-new-identity-gw@0.1.0 | NI-GW | Source seam; two marker paths |
| NI-A02 | NewIdentityResponse | Attestify Kernel OSS | NI-A01 | parent-owned bounded contract | kernel-new-identity-gw@0.1.0 | NI-GW | Exactly one non-nil existing Value |
| NI-A03 | NewIdentityResponseBuilder | Attestify Kernel OSS | NI-A02 | source realization | kernel-new-identity-gw@0.1.0 | NI-GW | No independent component or Value |
| NI-A04 | ULID | Attestify Kernel OSS | NI-A02 | identified Attestify Kernel documentation | Consumer contract revision 0.1.0; current 0.6.0 Value | retained | No new type or nil rule |
| NI-A05 | Error/provenance | Attestify Kernel OSS | NI-A01 | identified Attestify Kernel documentation | Current 0.6.0 Error and approved exact construction errors | retained | No new kind/remapping |
| NI-A06 | VoidGateway/AsyncVoidGateway/ResponseFuture | Attestify Kernel OSS | NI-A01 | identified Attestify Kernel documentation | Current shared foundations | retained | Preserve exact identities |
| NI-A07 | Deprecated IdentityGateway | Attestify Kernel OSS | NI-A01 | identified Attestify Kernel documentation | Current legacy source contract | retained | No breaking legacy change |
| NI-A08 | Focused seam/Response tests | Attestify Kernel OSS | NI-A01 | source realization | kernel-new-identity-gw@0.1.0 | NI-GW | NI-F04/05 |
| NI-A09 | Public consumer/compiler tests and fixtures | Attestify Kernel OSS | NI-A01 | source realization | kernel-new-identity-gw@0.1.0 | NI-GW | NI-F08–NI-F16; actual library |
| NI-A10 | Existing composition example | Attestify Kernel OSS example owner | NI-A01 | source realization | kernel-new-identity-gw@0.1.0 | NI-GW | NI-F17; no production Usecase added |
| NI-A11 | Consumer docs/package contents | Attestify Kernel OSS | NI-A01 | identified Attestify Kernel documentation | Local documentation convention and accepted guide | NI-GW | NI-F18–NI-F25; blueprint companions in package manifest |
| NI-A12 | External Rust-consumer qualification | Kernel OSS qualification owner | NI-A01 | qualification artifact | 09-qualification.md | NI-GW | One method; not Application qualification |
| NI-A13 | Identity monotonic Driver and Usecase | Identity owner | NI-A01 | source realization | Consumer contract Stateful Driver success ordering | external | Retained external obligation; no local implementation allocation |
| NI-A14 | Proprietary exact re-export | Facade owner | NI-A01 | source realization | Consumer contract Compatibility and migration | external | Coordination prerequisite to facade adoption; not OSS source acceptance |
| NI-A15 | Application dependency/registration | Framework owner | NI-A01 | source realization | Consumer contract Compatibility and migration | external | Actual graph evidence required before downstream readiness |
| NI-A16 | Product I/O/protocols/Handlers | Identity owner | NI-A13 | source realization | Existing external scope; no changed protocol selected | external | Excluded from this OSS implementation, not marked qualified |

## Source projects, platforms and size measurements

One changed source project: root kernel_oss Cargo project. One implementation
language: Rust edition 2024. One presently available verification platform family:
macOS host; no additional target/platform support is claimed or inferred.
One independently governed blueprint and component; one public-library consumer
qualification boundary. The generated 07 matrix now contains seven task rows after NI-D07 approval;
NI-TASK01–04 have completed bounded source work; human component acceptance, qualification acceptance and bounded closure are recorded. Classification is **large** because the accepted
breaking migration requires cross-repository facade/framework/consumer coordination.
Those owners' source is external; omitting their implementation from OSS does not
make the required compatibility handoff disappear. Use canonical large records.

All individually planned implementation/configuration/test paths are in the
[finalized manifest](components/NI-GW/source-layout-manifest.md). Blueprint files
are individually owned by the package manifest, not software components.

Final source readiness refinement: NI-F30–NI-F34 locate the two existing
test-only fixture types in required module homes with their companions. NI-F04
and NI-F08 reuse that one source subtree. No new software boundary/component
or independent behavioral target is introduced. NI-F17 retains only its declared
standalone educational shape explicitly approved at NI-D07. Implementation/source review is complete under NI-D08; component acceptance
is recorded. No production Driver scope or target was added.
