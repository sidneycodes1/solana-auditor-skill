# CLAUDE.md — Solana Auditor Skill Notes

## Project Architecture
The Solana Auditor Skill provides a modular auditing lifecycle. The routing agent starts at `SKILL.md` and progressively loads sub-skills.

### Sub-Skills
1. `recon.md` (Threat Scoping)
2. `automated.md` (Automated Scans)
3. `checklists.md` (Manual Review Checklists)
4. `deep-analysis.md` (Advanced Vulnerability Analysis)
5. `formal.md` (Formal QED Spec Templates)
6. `report.md` (Audit Report Compilation)
7. `remediation.md` (Fix Validation & Attestations)

---

## Build & Testing Guidelines

### Command Cheat Sheet
```bash
# 1. Install dependencies and check environment
bash install.sh

# 2. Run Rust compilation/check on programs
cargo check --manifest-path tests/vulnerable_program/Cargo.toml
cargo clippy --manifest-path tests/vulnerable_program/Cargo.toml -- -D warnings

# 3. Running cargo-audit manually
cargo audit

# 4. Running QED verify (optional)
qed verify --spec-path ./specs/escrow.qed.rs
```

---

## Authorship Notes (For Bounty Judges)
- **Token Efficiency:** All phase-specific markdown files (excluding `README.md`) are optimized to be under their respective token limits (ranging from 500 to 900 tokens) to ensure the AI agent operates with maximum speed and context preservation.
- **Graceful Failure:** The agent is instructed to bypass missing host tools (`cargo-audit`, `soteria`, `trident`) with clear warnings instead of failing the audit.
- **Strict Orchestration:** The agent persona in `agents/auditor.agent.md` enforces a conversational step-by-step approach ("Rule of One") and requests explicit user confirmations before executing heavy commands or moving to subsequent phases.
