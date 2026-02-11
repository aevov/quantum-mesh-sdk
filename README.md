# Quantum Mesh SDK (QNS / QDP)

Developed by **Aevov AI Technologies (aevov.ai)** under the **Afolabi Unified Framework (AUF)**.

The Quantum Mesh SDK is a standalone suite of tools enabling developers to resolve decentralized `.q` domains and connect to the Quantum Data Protocol (QDP).

## 🚀 Phase 2: Community Orbitals
This SDK facilitates Phase 2 of the cr8OS Foundation roadmap, empowering third-party developers to:
- **Natively integrate QNS**: Resolve names to content addresses via the primary mesh authority.
- **Facilitate Rewards**: Earn commissions by distributing `.q` domain registrations through your own application or browser.

## 🏛️ Primary Authority
By default, this SDK connects to:
- **`https://primary.quantum_mesh.q`** (Obfuscated Mesh Entry)
- **`https://my.quantumcloud.one`** (Official Registry)

## 📦 Components
- `qns-client`: The core resolver for name-to-address lookups.
- `qns-connect`: The "Domain Client Admin" for orbital-to-orbital bridging.
- `qreserve`: Escrow and reservation logic for domain acquisition.
- `qdp-client`: Data connectivity for the decentralized storage layer.
- `aevip-mesh`: Low-level P2P transport.

## 🤝 Partner Approval
To enable the **Distribution Reward Model** (earning commission on domain sales):
1. Integrate `qns-connect` into your project.
2. Call `request_partner_approval()` with your Foundation API key.
3. Facilitate purchases via the provided hooks to track your referral rewards.

For commercial partnership inquiries, contact: **licensing@cr8os.com**

© 2026 cr8OS Foundation / Babatope Jesse Afolabi. All Rights Reserved.
