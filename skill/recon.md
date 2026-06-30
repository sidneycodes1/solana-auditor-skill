# Phase 1: Threat Modeling & Scoping

This module guides the developer through a threat modeling interview to establish a security baseline.

## Scoping Questions

1. **Entry Point & Directory**
   - *Question:* "What is the path to the program entry point (e.g., `programs/escrow/src/lib.rs`)?"
   - *Why it matters:* Locating the entry point is required to map instructions, review account validations, and run CLI tooling on the correct paths.

2. **Framework & Architecture**
   - *Question:* "Is this program built using the Anchor framework, Native Rust (`solana_program`), or another architecture?"
   - *Why it matters:* Anchor handles a lot of serialization safety automatically. Native programs require manual instruction parsing, which is highly prone to owner/key validation bypasses.

3. **Actors & Roles**
   - *Question:* "Who are the trusted and untrusted actors in this system (e.g., Program Admin, User, Liquidity Provider, Oracle)?"
   - *Why it matters:* Defining privilege boundaries is essential to verifying that only authorized signers can execute sensitive commands.

4. **Trust Assumptions & Privileges**
   - *Question:* "What actions can the Admin perform? Can they upgrade the program, withdraw all fees, or pause operations?"
   - *Why it matters:* Centralization risk must be documented. Excessive admin privileges can lead to single-point-of-failure exploits or malicious upgrade rugs.

5. **Cross-Program Invocations (CPIs)**
   - *Question:* "Which external programs does this program invoke (e.g., Token-2022, Pyth, Jupiter, System Program)?"
   - *Why it matters:* Calling external programs introduces dependency risks. We must verify target program IDs and validate returned data.

6. **System Assets & Value at Risk**
   - *Question:* "What assets (SOL, SPL Tokens) does this program hold, and what is the maximum expected Value Locked?"
   - *Why it matters:* Helps establish the security budget and determines if formal verification (Phase 4) is highly recommended.

---

## Threat Model Table Template

Compile findings and save the threat model into `audit/threat-model.md` using this layout:

| Asset | Threat | Severity | Mitigation |
| :--- | :--- | :--- | :--- |
| Program Vault PDA | Unauthorized admin draining treasury via seed collision or re-initialization | High | Strict PDA validation using fixed seeds and program-derived addresses |
| User Balances | Arithmetic overflow/underflow when calculating staking rewards | Critical | Force checked arithmetic operations (`checked_add`, `checked_mul`) |
| Price Oracle | Stale or manipulated external price feeds leading to unfair liquidations | Medium | Check oracle update timestamp latency and enforce confidence intervals |

---

## Save Instructions
Upon completing the interview:
1. Document the developer's responses.
2. Draft a customized threat model table.
3. Save the results as markdown to: `audit/threat-model.md`.
