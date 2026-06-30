# Phase 4: Formal Verification

Formal verification mathematically proves that a program behaves according to its specifications under all possible input states.

## Core Concepts
Testing scans specific execution paths. Formal verification checks *all* possible inputs to prove invariants (e.g., "The contract vault can never hold fewer tokens than total depositors are owed").

## Integration Instructions
1. Identify high-risk instructions (e.g., withdrawals, token exchanges).
2. Extract the state preconditions, postconditions, and system invariants.
3. Model these constraints in QED specifications.

---

## QED Spec Template

```rust
// QED Spec Skeleton
precondition! {
    // Inputs must be valid before executing the instruction
    account_exists(target_account) &&
    is_signer(authority) &&
    target_account.owner == expected_owner
}

postcondition! {
    // Expected state transitions after executing the instruction
    authority_token_balance == old(authority_token_balance) + transfer_amount &&
    vault_token_balance == old(vault_token_balance) - transfer_amount
}

invariant! {
    // Global properties that must remain true forever
    vault_reserve_balance >= total_user_deposits
}
```

---

## Escrow Verification Example

Here is a formal specification for a simple Escrow program:

```rust
// Concrete Escrow Verification Spec
spec! {
    instruction: release_escrow,
    
    precondition! {
        is_signer(initializer) &&
        account_exists(escrow_state) &&
        escrow_state.initializer == initializer.key() &&
        escrow_state.release_timestamp <= current_time()
    },
    
    postcondition! {
        balance(vault) == 0 &&
        balance(initializer) == old(balance(initializer)) + old(balance(vault)) &&
        is_closed(escrow_state)
    },
    
    invariant! {
        total_escrowed_funds == balance(vault)
    }
}
```

---

## Running Verification

To run verification using the QED CLI, execute the command below:

```bash
qed verify --spec-path ./specs/escrow.qed.rs
```

For setup and details, refer to the [QED CLI Repository](https://github.com/qed-verify/qed).
