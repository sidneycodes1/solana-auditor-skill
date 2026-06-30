# Re-Audit & Remediation Workflow

User has fixed issues. Validate and document.

## Interview

**Agent:** "Which findings have you fixed? (e.g., F-01, F-03, F-05)"

User: "I fixed F-01 (signer check), F-03 (PDA seed), and F-05 (arithmetic)"

## Re-Check

Agent re-runs relevant checklist items:

```
F-01 (Access Control, Q4.1): "Does every instruction check the signer?"
→ User shows code: require_signer!(signer_info)
→ ✓ FIXED

F-03 (PDA Safety, Q2.2): "Are PDA seeds unique per instance?"
→ User shows new seed: [user_pubkey, nonce, "escrow"]
→ ✓ FIXED

F-05 (Arithmetic, Q5.1): "Does program check for overflow?"
→ User shows: amount.checked_add(balance)?
→ ✓ FIXED
```

## Remediation Statement

```markdown
## Remediation Summary

**Date:** YYYY-MM-DD
**Findings Addressed:** F-01, F-03, F-05 (3 of 5)
**Status:** REMEDIATED

### Changes Made

- F-01: Added signer validation to transfer instruction
- F-03: Refactored PDA seed to include user pubkey + nonce
- F-05: Replaced unchecked addition with checked_add()

### Remaining Items

- F-02 (High): Clippy warning on unsafe block → Still under review
- F-04 (Medium): Token-2022 decimal validation → Planned for next release

### Audit Confidence

With F-01, F-03, F-05 fixed, attack surface reduced from Critical to High.
Recommend re-full-audit before mainnet.
```

## Save Output
Appends to: `audit/report-YYYY-MM-DD.md` (or saves to `audit/remediation-YYYY-MM-DD.md`)
