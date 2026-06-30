# Phase 3: Manual Security Checklists

Walk through each section below. If any question is answered with **NO**, it must be registered as a finding in the final table.

---

## 1. Account Checks
**Q1: Are all input accounts validated to be owned by the expected program?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Missing Account Owner Validation | Severity: High | Remediation: Enforce owner check: `require_keys_eq!(account.owner, expected_program_id)`.

**Q2: Is initialization protected against re-initialization exploits?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Account Re-initialization Vulnerability | Severity: High | Remediation: Use Anchor `init` or enforce custom discriminator checks.

**Q3: Are all passed accounts verified to match expected public keys?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Missing Key Verification | Severity: Medium | Remediation: Add `require_keys_eq!(account.key(), expected_key)` check.

**Q4: Is rent exemption checked for dynamically created accounts?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Missing Rent Exemption Check | Severity: Medium | Remediation: Verify `Rent::get()?.is_exempt(lamports, data_len)`.

**Q5: Is account data serialization bounds-checked?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Unchecked Serialization Size | Severity: High | Remediation: Enforce max size limits on accounts to prevent OOB writes.

---

## 2. PDA Safety
**Q1: Are all PDAs derived using unique, deterministic seeds?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Weak PDA Seed Derivation | Severity: High | Remediation: Combine user keys or index values in seeds to prevent collisions.

**Q2: Is the bump seed validated against the canonical bump?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Unchecked PDA Bump | Severity: Medium | Remediation: Enforce canonical bump validation (`Pubkey::create_program_address`).

**Q3: Does account closure securely drain lamports and clear data?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Closed Account Data Re-use | Severity: High | Remediation: Set discriminator to closed, write zeros, then transfer lamports.

**Q4: Are seeds resistant to user-input manipulation/spoofing?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Malleable PDA Seeds | Severity: Critical | Remediation: Use fixed prefixes and validate user input length.

---

## 3. CPI Safety
**Q1: Is the target program ID verified before executing a CPI?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Unchecked CPI Program ID | Severity: Critical | Remediation: Assert `target_program.key == expected_program_id`.

**Q2: Are account structures passed to CPI validated for correct ownership?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Missing CPI Account Owner Check | Severity: High | Remediation: Assert ownership of all inputs passed to CPI.

**Q3: Are return values or execution results of CPI checked?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Unchecked CPI Result | Severity: Medium | Remediation: Verify the return value or handle errors gracefully.

**Q4: Are CPI instruction signers correct and necessary?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Missing CPI Signer Checks | Severity: High | Remediation: Validate that signers matches the expected authority.

---

## 4. Access Control
**Q1: Do state-changing instructions enforce that the caller is a Signer?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Missing Signer Check | Severity: Critical | Remediation: Add `signer` check or Anchor `Signer<'info>` type.

**Q2: Are privileged/admin functions gated by configured Admin keys?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Missing Admin Authorization | Severity: High | Remediation: Add assertion `require_keys_eq!(admin.key(), config.admin)`.

**Q3: Is role-based access control (RBAC) validation implemented correctly?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Weak RBAC Guard | Severity: Medium | Remediation: Validate caller's role metadata before executing instruction.

**Q4: Are program upgrade/migration authorities securely managed?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Open Upgrade Authority | Severity: Critical | Remediation: Transition upgrade authority to a multi-sig or DAO.

---

## 5. Arithmetic
**Q1: Do all calculations use checked arithmetic?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Unchecked Arithmetic Operations | Severity: Critical | Remediation: Replace `+`, `-`, `*`, `/` with `.checked_add()`, `.checked_sub()`, etc.

**Q2: Is order of operations optimized to prevent precision loss?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Division Before Multiplication | Severity: Medium | Remediation: Multiply all terms first before dividing.

**Q3: Are numeric typecasts safe from truncation or overflow?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Unsafe Casting | Severity: High | Remediation: Use `try_into().map_err(...)` instead of `as` casting.

**Q4: Is division by zero guarded against?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Unchecked Zero Division | Severity: High | Remediation: Enforce `require!(divisor > 0, ErrorCode::ZeroDiv)`.

---

## 6. Token-2022
**Q1: Are Token-2022 Account and Mint extensions validated?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Missing Token-2022 Validation | Severity: Medium | Remediation: Use Anchor `Interface` and `InterfaceAccount` types.

**Q2: Is the Transfer Fee extension handled during token transfers?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Unhandled Transfer Fee Extension | Severity: High | Remediation: Calculate actual received amount after deducting fees.

**Q3: Are mint/freeze authority checks enforced?**
- If YES: ✓ Pass
- If NO: ⚠️ Finding: Exposed Mint Control | Severity: High | Remediation: Validate mint authority changes.

---

## Save Instructions
Collect all findings where NO was answered. Save the results as markdown to: `audit/checklist-findings.md`.
