# Deep Vulnerability Analysis: Advanced Patterns

Beyond checklists, look for subtle vulnerability patterns unique to Solana.

## Pattern 1: Reentrancy-Like Issues

**What it is:** Recursive CPI or state corruption via instruction re-entrance

**Questions:**
- Can your instruction be called recursively via CPI?
- Does state mutate before external call returns?
- Could attacker manipulate order of state changes?

**Example:** Lending pool that updates user balance AFTER making CPI to lend token. 
Attacker calls borrow() again inside callback → double-borrows.

**Fix:** Stateless instructions, guards, or sync external state atomically.

---

## Pattern 2: Trivial Account Confusion

**What it is:** Program assumes account type but doesn't validate

**Questions:**
- Do you trust account.owner without checking it?
- Could attacker pass a lookalike account (same pubkey pattern)?
- Are discriminators checked to validate account state structure?

**Example:** Program expects mint account, attacker passes token account → crash or worse

**Fix:** Always validate account.owner, account.data length, discriminator prefix

---

## Pattern 3: PDA Seed Collision

**What it is:** Two different entities derive the same PDA, one corrupts the other's state

**Questions:**
- Are PDA seeds globally unique across all users/programs?
- Could two different instruction paths derive the same PDA with different contents?

**Example:** User A's escrow and User B's escrow both derive to same PDA → data corruption

**Fix:** Include user pubkey, unique nonce, or program ID in seeds. Test collisions.

---

## Pattern 4: Silent Arithmetic Loss

**What it is:** Rounding, division, or scaling loss that silently drains funds

**Questions:**
- Are lamports or token amounts ever divided? (risk of silent loss)
- Are conversion rates between assets calculated safely?
- Is precision preserved across multiple math operations?

**Example:** Swap pool calculates output as `input * 1000 / price`. If price=3001, 
output loses value due to integer division. Repeated swaps drain pool.

**Fix:** Check remainder, use fixed-point math, validate exchange rates match market.

---

## Pattern 5: Upgrade/Closure Backdoors

**What it is:** Program authority can upgrade to malicious code or close PDAs with user funds

**Questions:**
- Who can upgrade the program? (single key = honeypot risk)
- Can program authority drain PDA balances? (if yes, is it documented?)
- Can program be closed, leaving state unrecoverable?

**Example:** Token program allows "upgrade" → attacker upgrades to theft instruction

**Fix:** Multisig upgrade authority, timelock, or immutable program. PDAs should resist closure.

---

## Detection Flow

1. Ask each pattern question conversationally
2. For each YES: ⚠️ Finding with severity (often High/Critical)
3. Include remediation code snippet if applicable

## Save Output
Findings merge into: `audit/checklist-findings.md`
