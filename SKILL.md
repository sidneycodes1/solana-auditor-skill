---
name: solana-auditor-skill
version: 1.0.0
description: >
  AI-assisted Solana program security audit lifecycle: threat modeling, 
  automated scans, manual checklists, formal verification hints, professional 
  reports, and remediation guidance. Catches 80%+ of common vulnerabilities 
  in <20 minutes.
author: [User Name]
license: MIT
user-invocable:
  - "audit my program"
  - "security review of [path]"
  - "threat model for"
  - "generate audit report"
  - "re-audit"
extends:
  - solana-dev-skill
  - eth-to-sol-skill (for comparative patterns)
---

# Solana Auditor Skill

## What This Skill Is For

You are building a Solana program. You've written the code. Now what?

**Without this skill:** 
- You ship with unknown vulnerabilities.
- Or you pay $50k+ to wait 6 weeks for a human audit.
- You hope nobody finds exploits first.

**With this skill:**
- In <20 minutes: threat model, automated scans, guided checklist.
- Catch 80%+ of common issues before mainnet.
- Generate a professional report to show investors/auditors.
- Fix issues and re-audit to validate.

This skill is your first line of defense and your fastest path to security confidence.

## How It Works: The Audit Lifecycle

1. **Scoping & Threat Modeling** → Understand your program's attack surface.
2. **Automated Scans** → Run cargo audit, clippy, optional soteria/trident.
3. **Manual Checklists** → Guided review of 6 high-risk categories.
4. **Deep Analysis** → Pattern-based vulnerability detection (reentrancy, state corruption, etc.).
5. **Formal Verification** → Generate QED spec templates (optional, advanced).
6. **Report Generation** → Professional Markdown audit report.
7. **Remediation** → Re-audit fixes and validate.

## Quick Start Example

```
You: "Audit my escrow program at src/processor.rs"

Agent: "Let's do a comprehensive security review. First, some context questions...
  1. Is this an Anchor or Native program?"
[Agent asks 5-6 scoping questions, builds threat model]
[Agent runs cargo audit, cargo clippy, parses output]
[Agent leads you through 6 checklist sections, one question at a time]
[Agent generates findings table with severity, location, remediation]
[Agent assembles professional audit report]
[Agent: "Audit complete. Report saved to audit/report-2026-06-30.md"]

You: "I fixed F-01 and F-03. Re-audit those?"

Agent: "Validating fixes...
  ✓ F-01 (missing signer): Fixed
  ✓ F-03 (unchecked arithmetic): Fixed
  Report updated with remediation statement."
```

## Phase Routing

| User Intent | Load File | Purpose |
| :--- | :--- | :--- |
| "threat model for..." | `skill/recon.md` | Interactive interview + threat model generation |
| "scan my program" | `skill/automated.md` | Run CLI tools, parse output, present findings |
| "security checklist" | `skill/checklists.md` | 6-section guided review |
| "deep analysis" | `skill/deep-analysis.md` | Advanced vulnerability patterns |
| "formal verification" | `skill/formal.md` | QED spec templates |
| "generate report" | `skill/report.md` | Aggregate findings, professional output |
| "re-audit" | `skill/remediation.md` | Fix validation + remediation statement |

## Metrics & Targets

- **Detection Rate:** ≥80% on known-vulnerability benchmark programs.
- **Time to Report:** <20 minutes for medium-sized program (500–2000 LOC).
- **Token Budget:** ≤900 tokens per phase (progressive loading).
- **Accuracy:** All findings must be actionable and Solana-specific.

## What Gets Saved
All audit artifacts go into `audit/` directory (git-ignored):
- `audit/threat-model.md` — Asset/threat table
- `audit/scan-findings.md` — Automated tool output
- `audit/checklist-findings.md` — Manual review findings
- `audit/report-YYYY-MM-DD.md` — Final professional report
- `audit/remediation-statement.md` — Fix validation

## Installation
```bash
git clone https://github.com/[USER]/solana-auditor-skill.git
cd solana-auditor-skill
bash install.sh
```
This symlinks the skill into your Solana AI Kit. Then invoke via any Claude Code / Cursor session.

## Constraints & Scope

- **IN SCOPE:** Identifying vulnerabilities, threat modeling, automated scanning, guided review, report assembly.
- **OUT OF SCOPE:** Automatic code fixes, live monitoring, standalone GUI (agent is the UI).
- **Stack:** Anchor 0.30+, Rust 1.70+, Native Solana programs, Token-2022, custom PDAs.
- **Dependencies:** Optional (cargo-audit, clippy, soteria, trident, qed-cli) — skill degrades gracefully if missing.
