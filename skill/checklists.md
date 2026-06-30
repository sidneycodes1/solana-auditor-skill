# Security Checklists: 6 Categories

Ask each question one at a time. If NO → draft a finding.

## 1. Account Validation (5 checks)

- **Q1.1:** Does your program validate account ownership? (check account.owner)
  - NO → Finding: "Missing account owner validation"
  
- **Q1.2:** Does your program check account is initialized? (check rent-exempt, data length)
  - NO → Finding: "Uninitialized account not checked"

- **Q1.3:** Does your program prevent account re-initialization? (use discriminator or state flag)
  - NO → Finding: "Account can be re-initialized"

- **Q1.4:** For PDAs: Is derivation deterministic? (seeds + bump consistent)
  - NO → Finding: "Non-deterministic PDA derivation"

- **Q1.5:** Does program handle rent-exempt accounts? (no closing unless necessary)
  - NO → Finding: "Rent-exempt account closure risk"

## 2. PDA Safety (5 checks)

- **Q2.1:** Is PDA bump derived correctly? (use find_program_address or store bump)
  - NO → Finding: "PDA bump not derived or mismatched"

- **Q2.2:** Are PDA seeds unique per instance? (avoid collision)
  - NO → Finding: "Potential PDA collision"

- **Q2.3:** Can PDA be closed maliciously? (check closure permissions)
  - NO → Finding: "PDA can be closed without authorization"

- **Q2.4:** Does program validate PDA account type? (check data prefix/discriminator)
  - NO → Finding: "PDA account type not validated"

- **Q2.5:** Is PDA rent exempt enforced? (can't be drained)
  - NO → Finding: "PDA rent-exemption not enforced"

## 3. CPI Safety (5 checks)

- **Q3.1:** Does program validate CPI signer? (check if signer required for instruction)
  - NO → Finding: "CPI signer not validated"

- **Q3.2:** Does program check account types in CPI? (e.g., token mint type)
  - NO → Finding: "CPI account type not validated"

- **Q3.3:** Does program validate CPI amounts/parameters? (no blindly trusting return value)
  - NO → Finding: "CPI return value not validated"

- **Q3.4:** Can CPI be re-invoked? (reentrancy protection)
  - NO → Finding: "Potential CPI reentrancy"

- **Q3.5:** Are CPI accounts marked mutable correctly? (no read-only account modified)
  - NO → Finding: "CPI account mutability mismatch"

## 4. Access Control (5 checks)

- **Q4.1:** Does every instruction check the signer? (require_signer! or manual)
  - NO → Finding: "Missing signer validation"

- **Q4.2:** Does program validate signer identity? (expected owner, admin, multisig)
  - NO → Finding: "Signer not authenticated"

- **Q4.3:** Can unauthorized users modify state? (permissions checked for state mutations)
  - NO → Finding: "Unauthorized state mutation possible"

- **Q4.4:** Does program use role-based access? (e.g., admin vs user checks)
  - NO → Finding: "No role-based access control"

- **Q4.5:** Is access control bypass-proof? (can't escalate permissions)
  - NO → Finding: "Potential privilege escalation"

## 5. Arithmetic & Overflow (4 checks)

- **Q5.1:** Does program check for overflow/underflow? (use checked_* or SafeMath equivalent)
  - NO → Finding: "Integer overflow/underflow risk"

- **Q5.2:** Are decimals/precision handled correctly? (no loss of funds due to rounding)
  - NO → Finding: "Decimal precision loss"

- **Q5.3:** Does program validate input ranges? (no negative amounts, reasonable max)
  - NO → Finding: "Input validation missing"

- **Q5.4:** Are lamport calculations safe? (multiply/divide order correct)
  - NO → Finding: "Unsafe lamport calculation"

## 6. Token-2022 & Extensions (4 checks)

- **Q6.1:** Does program check Token-2022 mint extensions? (e.g., transfer fee, non-transferable)
  - NO → Finding: "Token-2022 extensions not validated"

- **Q6.2:** Does program handle token hooks? (transfer callback risks)
  - NO → Finding: "Token hook security not considered"

- **Q6.3:** Are token amounts accurate post-extensions? (no fee bypass)
  - NO → Finding: "Token-2022 fee bypass possible"

- **Q6.4:** Does program validate token decimals? (no loss of precision due to decimal mismatch)
  - NO → Finding: "Token decimal validation missing"

## Aggregate Findings

Compile all "NO" answers into:

| ID | Category | Question | Severity | Remediation |
| :--- | :--- | :--- | :--- | :--- |
| F-01 | Access Control | Signer validation | Critical | Add require_signer! macro |
| F-02 | Arithmetic | Overflow check | High | Use checked_add() |

## Save Output
Agent saves to: `audit/checklist-findings.md`
