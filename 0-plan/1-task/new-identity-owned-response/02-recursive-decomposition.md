# Recursive decomposition

[Work Package](00-work-package.md), sections 4/7, owns progression and decisions.
Walk complete means every discovered relationship is visited and treated; it is
not implementation completion. Item status follows its governed artifact's current
component state; NI-GW is complete/realized after source review and actual user acceptance, while retained/external
entries retain their own scope. External source obligations are excluded only from OSS edits and
acceptance; their real handoff/qualification requirements remain open externally.

| Walk ID | Parent/root | Owner | Relationship discovered | Discovered artifact/boundary | Governing treatment | Governing reference | Component record | Decision/blocker | Status | Disposition | Next action | Complete |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-W01 | root | Attestify Kernel OSS | root | NI-A01 Gateway seam (sync/async one capability) | identified Attestify Kernel documentation | kernel-new-identity-gw@0.1.0 | NI-GW | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Actual source/review evidence and user acceptance recorded at NI-GW owners | yes |
| NI-W02 | NI-A01 | Attestify Kernel OSS | support/consumer boundary | NI-A02 NewIdentityResponse | parent-owned bounded contract | kernel-new-identity-gw@0.1.0 | NI-GW | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Actual source/review evidence and user acceptance recorded at NI-GW owners | yes |
| NI-W03 | NI-A02 | Attestify Kernel OSS | support/consumer boundary | NI-A03 NewIdentityResponseBuilder | source realization | kernel-new-identity-gw@0.1.0 | NI-GW | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Actual source/review evidence and user acceptance recorded at NI-GW owners | yes |
| NI-W04 | NI-A02 | Attestify Kernel OSS | support/consumer boundary | NI-A04 ULID | identified Attestify Kernel documentation | Consumer contract revision 0.1.0; current 0.6.0 Value | retained | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Retained source byte-identical and required preservation tests passed; prerequisite only | yes |
| NI-W05 | NI-A01 | Attestify Kernel OSS | support/consumer boundary | NI-A05 Error/provenance | identified Attestify Kernel documentation | Current 0.6.0 Error and approved exact construction errors | retained | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Retained source byte-identical and required preservation tests passed; prerequisite only | yes |
| NI-W06 | NI-A01 | Attestify Kernel OSS | support/consumer boundary | NI-A06 VoidGateway/AsyncVoidGateway/ResponseFuture | identified Attestify Kernel documentation | Current shared foundations | retained | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Retained source byte-identical and required preservation tests passed; prerequisite only | yes |
| NI-W07 | NI-A01 | Attestify Kernel OSS | support/consumer boundary | NI-A07 Deprecated IdentityGateway | identified Attestify Kernel documentation | Current legacy source contract | retained | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Retained source byte-identical and required preservation tests passed; prerequisite only | yes |
| NI-W08 | NI-A01 | Attestify Kernel OSS | support/consumer boundary | NI-A08 Focused seam/Response tests | source realization | kernel-new-identity-gw@0.1.0 | NI-GW | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Actual source/review evidence and user acceptance recorded at NI-GW owners | yes |
| NI-W09 | NI-A01 | Attestify Kernel OSS | support/consumer boundary | NI-A09 Public consumer/compiler tests and fixtures | source realization | kernel-new-identity-gw@0.1.0 | NI-GW | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Actual source/review evidence and user acceptance recorded at NI-GW owners | yes |
| NI-W10 | NI-A01 | Attestify Kernel OSS example owner | support/consumer boundary | NI-A10 Existing composition example | source realization | kernel-new-identity-gw@0.1.0 | NI-GW | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Actual source/review evidence and user acceptance recorded at NI-GW owners | yes |
| NI-W11 | NI-A01 | Attestify Kernel OSS | support/consumer boundary | NI-A11 Consumer docs/package contents | identified Attestify Kernel documentation | Local documentation convention and accepted guide | NI-GW | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | Actual source/review evidence and user acceptance recorded at NI-GW owners | yes |
| NI-W12 | NI-A01 | Kernel OSS qualification owner | support/consumer boundary | NI-A12 External Rust-consumer qualification | qualification artifact | 09-qualification.md | NI-GW | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | complete | realized | NI-Q01/02/03 separately executed, passed and accepted by the user at 09; bounded closure recorded at 10 | yes |
| NI-W13 | NI-A01 | Identity owner | support/consumer boundary | NI-A13 Identity monotonic Driver and Usecase | source realization | Consumer contract Stateful Driver success ordering | external | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | planned | excluded | Treatment and current evidence identified; Retained external obligation; no local implementation allocation | yes |
| NI-W14 | NI-A01 | Facade owner | support/consumer boundary | NI-A14 Proprietary exact re-export | source realization | Consumer contract Compatibility and migration | external | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | planned | excluded | Treatment and current evidence identified; Coordination prerequisite to facade adoption; not OSS source acceptance | yes |
| NI-W15 | NI-A01 | Framework owner | support/consumer boundary | NI-A15 Application dependency/registration | source realization | Consumer contract Compatibility and migration | external | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | planned | excluded | Treatment and current evidence identified; Actual graph evidence required before downstream readiness | yes |
| NI-W16 | NI-A13 | Identity owner | support/consumer boundary | NI-A16 Product I/O/protocols/Handlers | source realization | Existing external scope; no changed protocol selected | external | NI-D03/06/07 approved for Kernel scope; NI-D08 approved for Kernel execution; external owners retain their gates | planned | excluded | Treatment and current evidence identified; Excluded from this OSS implementation, not marked qualified | yes |

## Family closure

No new caller Request, child Usecase, orchestration, Event Handler, dedicated Event,
independent Value/Entity/Strategy, native resource, Protocol, I/O/client Driver or
Application runtime is introduced. The existing example's Usecase is a checked
consumer illustration, not a production component invented for this feature.
Response/builder stay under the same capability; no shared Driver resource is
moved into Kernel. Source tests remain with NI-GW.

The source walk visits each directory/file/module exposure/test companion in the
finalized manifest and reaches only retained standard-library operations and
existing foundations. No further owned behavioral boundary was discovered.
Changes discovered during later design/review must re-enter this queue. Final source-layout preparation is now complete after NI-D06, with approval
approved at NI-D07; the seven-task 07 matrix is now generated. Source
implementation/source review is complete under NI-D08; NI-GW is complete/realized after
actual human component acceptance. Actual task, target and acceptance evidence
retains its separate owner.
