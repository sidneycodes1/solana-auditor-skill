# Formal Verification: QED Specifications

For advanced security, generate machine-verifiable specs.

## What is Formal Verification?

Formal verification proves mathematically that code satisfies a spec. 
For Solana: generates QED specs that define preconditions (state before), 
postconditions (state after), and invariants (always true).

## QED Spec Template

```rust
// Example: Transfer instruction
#[qed_spec]
pub fn transfer(
    from: &mut Account,
    to: &mut Account,
    amount: u64,
) -> Result<()> {
    precondition! {
        from.balance >= amount,  // Pre: from has funds
        to.owner == program_id    // Pre: recipient is valid
    }
    
    postcondition! {
        from.balance == old(from.balance) - amount,  // Post: from loses amount
        to.balance == old(to.balance) + amount       // Post: to gains amount
    }
    
    invariant! {
        from.balance + to.balance == old(from.balance + to.balance)  // Total conserved
    }
}
```

## Instructions to Generate Your Spec

1. Copy your instruction handler (entry point only)
2. Identify state inputs and outputs
3. Fill in pre/post conditions
4. Define invariants (what must always be true)
5. Run: `qed verify --spec your-spec.qed`

## Common Invariants for Solana

- **Conservation:** Total lamports/tokens before = after
- **Monotonicity:** User balance never decreases (if no withdrawal)
- **Authorization:** Only signer can mutate their own state
- **Rent:** PDAs remain rent-exempt

## Save Output

Spec is user's responsibility to integrate. 
Agent saves template to: `audit/formal-spec-template.qed`
