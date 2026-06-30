# Solana Auditor Skill

This is the router and entry point for the Solana Security Auditor. It directs the AI agent to the appropriate phase of the audit lifecycle based on user intent.

## Trigger Phrases
- "audit my [program/token/dapp]"
- "threat model [for...]"
- "run automated [scans/tools]"
- "run [manual/security/checklists]"
- "run formal verification"
- "generate [audit/security] report"
- "re-audit"

## Phase Menu
1. **Scoping & Threat Modeling** → [recon.md](./recon.md)
2. **Automated Scans** → [automated.md](./automated.md)
3. **Manual Checklists** → [checklists.md](./checklists.md)
4. **Formal Verification** → [formal.md](./formal.md)
5. **Generate Report** → [report.md](./report.md)
6. **Re-audit** → [remediation.md](./remediation.md)

## How It Works
The Solana Auditor Skill guides developers through a complete audit lifecycle. Starting with an interactive threat modeling session, the auditor runs automated analysis tools, runs manual checks on accounts, PDAs, CPIs, access controls, arithmetic operations, and Token-2022 extensions, generates formal verification specs, compiles the final audit report, and processes remediation verification.

## Quick Start
To start a new audit, type:
`audit my program at <path_to_program>`

*Note: The token budget for each phase is restricted to ≤900 tokens to preserve context and ensure speed.*
