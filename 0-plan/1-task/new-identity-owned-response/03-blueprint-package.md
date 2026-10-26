# New Identity blueprint package manifest

## Package identity

```text
blueprint_id: kernel-new-identity-gw
blueprint_version: 0.1.0
blueprint_type: gateway
blueprint_variant: omitted (not an I/O Driver)
owner: independently governed Attestify Kernel OSS
parent_blueprint: none — existing Kernel foundation, not a Domain-owned child
blueprint_home: docs/gateway/new_identity
package_status: approved
package_disposition: active
```

## Package authority and lifecycle

This complete scoped manifest owns package files and conformance. [Blueprint
Readiness](04-blueprint-readiness.md) owns the gate result; Work Package section
7 owns NI-D06 approval. `approved` records NI-D06 exact package approval, not implementation,
component acceptance or release. Metadata contains only the current identity and
relationships. All package paths below are repository-relative.

## Contract decisions and approvals

NI-D01 retains exact consumer design approval; NI-D02 its prior promotion; NI-D03
now approves committed baseline/no-new-analysis entry. NI-D06 now records this complete
package’s approval. The earlier navigation addition preserved behavior. NI-D08 now also authorizes
truthful implemented/unreleased availability and the equivalent complete example.
Exact original NI-D06 inputs remain in Work Package section 7; current hashes
below identify maintained bytes, not a retroactive claim of identical approval inputs.
No source/layout/specification approval is inferred from package approval.

## Required package files

| Package ID | Path | Operation | Artifact role | Governing template/source | Required contents | Parent package ID | Related targets | Status | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-PKG01 | docs/gateway/new_identity/README.md | modify | consumer contract | Approved contract revision 0.1.0 | Approved behavior unchanged; NI-D08 source-availability wording and complete example | none | NI-T01–NI-T18 | approved | active |
| NI-PKG02 | docs/gateway/new_identity/blueprint.md | create | common blueprint body | Common spine + mapped Gateway/Bounded Contract guides | Complete paths, targets, ownership, errors and traceability | NI-PKG01 | NI-T01–NI-T18 | approved | active |
| NI-PKG03 | docs/gateway/new_identity/blueprint.toml | create | metadata | Common metadata schema | Exact identity/owner/type; no lifecycle/approval/source mappings | NI-PKG02 | NI-T13 | approved | active |
| NI-PKG04 | docs/gateway/new_identity/diagrams/sequence.puml | create | diagram source | Gateway sequence + local documentation layout | One no-input operation and finalized Response/error alternatives | NI-PKG02 | NI-T01/02/07–NI-T09/17/18 | approved | active |
| NI-PKG05 | docs/gateway/new_identity/diagrams/sequence.svg | create | rendered diagram | PlantUML render of NI-PKG04 | Readable exact source correspondence | NI-PKG04 | NI-T01/02/07–NI-T09/17/18 | approved | active |


The docs/ home is selected by actual independent Kernel ownership and the local
library documentation convention. It does not introduce a Domain or generic
product directory migration. A single blueprint governs the parent-owned Response
and builder; those support objects have no separate metadata/blueprint/component.

## Generated and external artifact manifest

| Artifact ID | Path | Artifact type | Generator/external owner | Source location or command | Related package/targets | Committed? | Update trigger | Verification evidence | Status | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-GEN01 | docs/gateway/new_identity/diagrams/sequence.svg | rendered SVG | Installed PlantUML | plantuml -tsvg docs/gateway/new_identity/diagrams/sequence.puml | NI-PKG04/05; sequence targets | no; current untracked candidate | Sequence source changes | Local renderer succeeded; source/SVG pair and visual inspection | approved | active |


Retained ULID, Error and shared roles/future are internal dependencies, not
externally owned or generated package artifacts; their exact paths are owned by
the finalized source-layout manifest. No native/production source is generated.
NI-F24 has added the SVG/TOML documentation include patterns. The current package
listing includes all five New Identity package artifacts. Released Kernel OSS
0.6.0 remains unchanged.

## Common-template conformance

| Common section | Present or not applicable | Location | Specialized mapping | Review note |
| --- | --- | --- | --- | --- |
| Purpose | present | blueprint.md#purpose | Capability purpose | Verified current text; no source/test-result inventory |
| Scope and exclusions | present | blueprint.md#scope | Ownership boundary and external Driver scope | Verified current text; no source/test-result inventory |
| Participants and boundaries | present | blueprint.md#participants-and-boundaries | Ownership / Local or shared ownership | Verified current text; no source/test-result inventory |
| Behavioral flow | present | blueprint.md#behavioral-flow | Gateway Behavioral flow | Verified current text; no source/test-result inventory |
| Logical paths | present | blueprint.md#logical-paths | Gateway and Response construction paths | Verified current text; no source/test-result inventory |
| Contract | present | blueprint.md#contract | Input/execution/Response, state, transaction and compatibility subsections | Verified current text; no source/test-result inventory |
| Diagrams | present | blueprint.md#diagrams | Required primary sequence source and SVG | Verified current text; no source/test-result inventory |
| Failure and boundary behavior | present | blueprint.md#failure-and-boundary-behavior | Exact construction errors and unchanged Driver propagation | Verified current text; no source/test-result inventory |
| Verification targets | present | blueprint.md#verification-targets | 18 stable path/invariant targets; no source inventories | Verified current text; no source/test-result inventory |
| Traceability | present | blueprint.md#traceability | Exact local contract revision and bounded technical allocations | Verified current text; no source/test-result inventory |


## Specialized-template mapping and non-applicability

| Gateway section / requirement | Exact treatment |
| --- | --- |
| Capability purpose / ownership / local or shared | Purpose, Participants; explicitly identified independent Attestify Kernel ownership. Domain-only parent Usecase/reuse-count rules do not reassign this existing shared Kernel seam. |
| Implementation state ownership | Contract Implementation state: no production Driver or retained resource in Kernel. External sequence constraints are documented faithfully only. |
| Request | Explicit no-input; no Request or Request builder. |
| Formal Response and builder | Contract Parent-owned Response, errors and consumer guide exact Rust interface. One-field payload does not waive finalization. |
| Driver-neutral behavior / transaction / concurrency / recovery | NI-P07–NI-P09 and Contract; no invented conflict, not-found, deadline or backend behavior. |
| Logical paths / failure behavior | NI-P01–NI-P09; missing/nil separated and exact, pass-through preserves original Error. |
| Driver mapping/leakage | No vendor/native data crosses the seam; exact safe construction errors and redacted Debug. No native mapping implementation exists here. |
| Diagrams | Required sequence provided. Additional activity/state/class views add no selected rule beyond paths and one-field structure. |
| Used by / Fulfilled by / Protocol references | External consumers/Driver ownership are explicit boundaries, not invented exact blueprints. No production Driver or Protocol is allocated to this OSS slice. |
| Realization Specification | No additional language/platform/library contract identified beyond approved Rust consumer contract and selected language rules. Reassess before source readiness; no empty specification or prohibited source-project home. |

## Metadata and relationship checks

- [x] Exact ID/version/type/owner recorded; variant and parent omitted with reasons.
- [x] Metadata parses and has no lifecycle, delivery, approval or qualification fields.
- [x] Parent-owned support relationships and intentional public exports are explicit.
- [x] All common/specialized sections mapped; no unresolved behavior placeholders.
- [x] Actual Kernel package home follows current local documentation ownership.

## Diagram checks

- [x] Standalone PlantUML and matching rendered SVG exist as individually inventoried files.
- [x] Prose, paths and sequence agree on one no-input operation and Response/error alternatives.
- [x] Both source and SVG are linked from the blueprint.
- [x] Additional views are explicitly unnecessary for the bounded wrapper contract.

## Planned-to-actual package comparison

| Package ID | Planned path | Actual path | Operation completed | Required contents present | Metadata correct | Diagram/source pair correct | Result | Finding/disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NI-PKG01 | docs/gateway/new_identity/README.md | docs/gateway/new_identity/README.md | yes (documentation only) | yes | N/A | N/A | matches planned package | No unresolved package finding |
| NI-PKG02 | docs/gateway/new_identity/blueprint.md | docs/gateway/new_identity/blueprint.md | yes (documentation only) | yes | N/A | N/A | matches planned package | No unresolved package finding |
| NI-PKG03 | docs/gateway/new_identity/blueprint.toml | docs/gateway/new_identity/blueprint.toml | yes (documentation only) | yes | yes | N/A | matches planned package | No unresolved package finding |
| NI-PKG04 | docs/gateway/new_identity/diagrams/sequence.puml | docs/gateway/new_identity/diagrams/sequence.puml | yes (documentation only) | yes | N/A | yes | matches planned package | No unresolved package finding |
| NI-PKG05 | docs/gateway/new_identity/diagrams/sequence.svg | docs/gateway/new_identity/diagrams/sequence.svg | yes (documentation only) | yes | N/A | yes | matches planned package | No unresolved package finding |


## Package readiness result

Authoritative result: [04 Readiness result](04-blueprint-readiness.md#readiness-result).
Effective package approval: NI-D06 in Work Package section 7. Current approved
file identities follow; hashes identify reviewed inputs, not permission.

| Package ID | Current file | SHA-256 |
| --- | --- | --- |
| NI-PKG01 | docs/gateway/new_identity/README.md | af962e213a8803c6e869618664ae06a839b95a550ed1271a2babdb653d9fb0ce |
| NI-PKG02 | docs/gateway/new_identity/blueprint.md | f8a2379c532fe9dad87e3314d605ebdc0646aa04fab4e204a2cc04f9811c7180 |
| NI-PKG03 | docs/gateway/new_identity/blueprint.toml | 66b05645f17196b0ecc2e486ee1b18ea88a0133f3356afa3cc24dcb71e880ba0 |
| NI-PKG04 | docs/gateway/new_identity/diagrams/sequence.puml | d591511dd521b21df2d940e1465134d793fc4d1d0d30fdb7ecc681e6d100346f |
| NI-PKG05 | docs/gateway/new_identity/diagrams/sequence.svg | d63d0fc77860d813a9e74e62153e8e31031e969cfec106d1fe55e66907072df0 |

Current guide impact (NI-D08 source implementation): changed only its opening
availability paragraph, signature-notation lead-in and existing usage example/
explanation. The fields, signatures, construction/error/trait rules, Driver
ordering, migration and scope clauses are unchanged. No duplicate guide or
approval record was created. The four other blueprint package files are byte-
identical to NI-D06; source-stage review checks the actual guide example and
source/package fidelity separately from design approval.
