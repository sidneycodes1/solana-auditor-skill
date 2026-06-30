# Automated Security Scans

Run Rust tooling against your program.

## Commands to Execute

**1. Cargo Audit (Dependency vulnerabilities)**
```bash
cargo audit --json 2>/dev/null || echo "⚠ cargo-audit not installed. Skipping."
```

**2. Cargo Clippy (Rust best practices)**
```bash
cargo clippy -- -D warnings 2>&1 | grep -E "(unsafe|unwrap|panic|security)" || echo "✓ No clippy warnings"
```

**3. Soteria (Optional: Solana-specific patterns)**
```bash
soteria -R . 2>/dev/null || echo "⚠ soteria not installed. Skipping."
```

**4. Trident (Optional: Fuzzing)**
```bash
trident 2>/dev/null || echo "⚠ trident not installed. Skipping."
```

## Findings Table Template

| ID | Tool | Finding | Severity | Location | Recommendation |
| :--- | :--- | :--- | :--- | :--- | :--- |
| S-01 | cargo-clippy | Unchecked unwrap() | Medium | processor.rs:45 | Use ? operator or match |
| S-02 | manual review | Missing signer check | Critical | processor.rs:12 | Add require_signer! |

## Save Output
Agent saves to: `audit/scan-findings.md`
