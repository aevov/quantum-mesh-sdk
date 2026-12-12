# Quantum Mesh SDK (QNS / QDP)

Developed by **Aevov AI Technologies (aevov.ai)** under the **Afolabi Unified Framework (AUF)**.

The Quantum Mesh SDK is the "Nervous System" of the AUF ecosystem, enabling developers to resolve decentralized `.q` domains and connect to the Quantum Data Protocol (QDP).

## 🚀 Phase 2: Community Orbitals
This SDK facilitates Phase 2 of the cr8OS Foundation roadmap, empowering third-party developers to:
- **Natively integrate QNS**: Resolve names to content addresses via the primary mesh authority - More about QNS here: https://github.com/aevov/qns
- **Facilitate Rewards**: Earn commissions by distributing `.q` domain registrations through your own application or browser.

## 🏛️ Ecosystem Interplay

The Mesh SDK acts as the gateway between the **Nara Engine** (Execution) and the **Intelligence Suite** (Theory).

- **Data Transit**: Flows through `qdp-client` to the persistent `QuantumFS` layer.
- **Resolution**: `qns-client` provides the addressing metadata required by the Nara HTTQ handlers to route requests over the mesh.
- **Client Rewards**: `qns-connect` facilitates the official distribution of domains through third-party "Community Orbitals".

## 🛠️ Connection Guide
1.  **Dependency**: Add `quantum-mesh-sdk` to your `Cargo.toml`.
2.  **Resolution**: Use `QnsClient::default_orbitals()` to connect to the primary foundation authority.
3.  **Revenue**: Obtain a Foundation API key to unlock `request_partner_approval()` and start earning rewards.

## Position Layer

The `.q` addressing this SDK resolves is specified in [aevov/qns-specification](https://github.com/aevov/qns-specification) and
[aevov/qns](https://github.com/aevov/qns), and both implement a position stated elsewhere. [aevov/philosophy-of-intelligence](https://github.com/aevov/philosophy-of-intelligence) publishes that position as seven papers, with an attribution record
naming Ifá cosmology as the root, and the same papers are rendered as pages on
[spaces/wpwakanda/philosophy-of-intelligence](https://huggingface.co/spaces/wpwakanda/philosophy-of-intelligence).
[aevov/physics-of-intelligence](https://github.com/aevov/physics-of-intelligence) states the conditions, and the wave bands a mesh-native naming claim is
graded against are in [quantum-web-standards/WAVE-LADDER.md](https://github.com/aevov/quantum-web-standards/blob/main/WAVE-LADDER.md). This SDK states a client surface and adds
no premise to that position.

© 2026 cr8OS Foundation / Babatope Jesse Afolabi. All Rights Reserved.
