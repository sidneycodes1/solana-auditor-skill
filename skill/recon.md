# Threat Modeling & Scoping Interview

You are about to audit a Solana program. This phase builds a threat model 
so you understand what we're protecting and from whom.

## Scoping Questions (Ask one at a time, conversationally)

**Q1: Entry Point**
- "What's the main instruction handler we're auditing? (e.g., src/processor.rs:process_execute)"

**Q2: Program Type**
- "Is this an Anchor program, Native Rust, or custom framework?"

**Q3: Trust Model**
- "Who are the trusted actors? (e.g., Program Admin, Token Owner, NFT Holder, Validator, RPC Node)"

**Q4: Assets & Values**
- "What does your program protect? (e.g., user funds, NFTs, governance tokens, state data)"
- "What's the maximum loss if exploited? (estimate in USD or lamports)"

**Q5: CPIs & External Calls**
- "Does your program call other programs? List them: (e.g., spl-token, metaplex, serum)"

**Q6: Risk Appetite**
- "What's your risk tolerance? (Critical/High/Medium/Low)"

## Threat Model Table Template

Compile answers into this table:

| Asset | Threat | Actor | Impact | Severity | Mitigation |
|-------|--------|-------|--------|----------|-----------|
| User Funds | Unauthorized withdrawal | Malicious caller | Full loss | Critical | Signer check + PDA derivation |
| NFT Registry | PDA corruption | State mutation | Data loss | High | Account type check + rent |
| Governance Votes | Reentrancy | Recursive CPI | Double voting | High | Reentrancy guard or stateless instruction |

## Save Output
Agent saves to: `audit/threat-model.md`
