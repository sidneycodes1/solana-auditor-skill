# Audit Report Generation

Assemble all findings into a professional, audit-firm-grade report.

## Report Template

```markdown
# Security Audit Report

**Program:** [Name]
**Auditor:** Solana Auditor Skill (AI-Assisted)
**Date:** YYYY-MM-DD
**Scope:** [entry point / files audited]

## Executive Summary

**Risk Level:** [Critical / High / Medium / Low]

This audit identified X findings across Y categories. 
[1-2 sentence summary of key risks and impact]

Estimated severity: 
- Critical: X (could lose funds)
- High: X (could compromise security)
- Medium: X (could degrade functionality)
- Low: X (best practices)

---

## Methodology

1. Threat modeling & scoping
2. Automated scanning (cargo audit, clippy, soteria)
3. Manual checklist review (Account, PDA, CPI, Access Control, Arithmetic, Token-2022)
4. Deep pattern analysis (reentrancy, state corruption, precision loss)
5. Report generation

**Tools Used:** cargo-audit, cargo-clippy, soteria (optional), manual review

---

## Scope

**Entry Points:** [files reviewed]
**In Scope:** [what was audited]
**Out of Scope:** [what was not reviewed]

---

## Findings

| ID | Title | Severity | File | Remediation |
| :--- | :--- | :--- | :--- | :--- |
| F-01 | Missing Signer Check | Critical | processor.rs:12 | Add `require_signer!(signer_info)` |
| F-02 | Unchecked Arithmetic | High | math.rs:45 | Replace `+` with `checked_add()` |
| F-03 | PDA Seed Collision Risk | Medium | pda.rs:78 | Validate seed uniqueness across calls |

---

## Threat Model

| Asset | Threat | Actor | Impact | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| User Funds | Unauthorized Withdrawal | Attacker | Total Loss | Signer validation + PDA checks |

---

## Appendix A: Automated Scan Output

[Cargo audit / clippy output]

---

## Appendix B: Checklist Responses

[Full checklist responses from manual review]

---

## Remediation Guidance

For each finding, implement the suggested fix and re-run this audit to validate.

---

## Next Steps

1. Review findings with team
2. Fix each issue (use severity to prioritize)
3. Run re-audit to validate fixes
4. Consider formal verification for critical paths
5. Before mainnet: have human auditor review this report
```

## Aggregate Findings

Combine:
- `threat-model.md`
- `scan-findings.md`
- `checklist-findings.md`
- `deep-analysis.md`

Into report template above.

## Save Output

`audit/report-YYYY-MM-DD.md`
