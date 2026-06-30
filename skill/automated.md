# Phase 2: Automated Security Scans

This module executes automated tools to identify vulnerable dependencies, compile-time warnings, and code smells.

## Tool Execution Commands

Execute the following commands from your program's root directory:

```bash
# 1. Dependency Vulnerability Check
cargo audit --json 2>/dev/null || echo "cargo-audit not installed"

# 2. Compiler Lints & Code Quality
cargo clippy -- -D warnings 2>&1 | grep -E -i "security|unsafe|unwrap|expect|panic" || echo "clippy clean or failed"

# 3. Static Analysis (Soteria - Optional)
soteria -R . 2>/dev/null || echo "soteria not installed"

# 4. Fuzzing & Property Testing (Trident - Optional)
trident fuzz run 2>/dev/null || echo "trident not installed"
```

## Output Parsing & Guidelines
- **cargo-audit**: Look for security advisories on dependencies. Any critical/high advisory must be patched by updating Cargo.toml.
- **clippy**: Focus on unsafe blocks, unchecked arithmetic, and unwrap/expect calls. Standard practice is to replace panicking calls with custom errors (e.g., `return Err(ProgramError::InvalidAccountData.into())`).
- **soteria**: Check for specific warnings about account validation and missing checks.
- **trident**: Review logs for fuzzing crashes, assertions, or panic triggers.

## Graceful Degradation
If a tool is missing, flag it as **[NOT INSTALLED]** in the report. Warn the developer that the audit will continue without this check, but recommend installing it later for a thorough review.

---

## Scan Findings Template

Record findings and save them to `audit/scan-findings.md`:

| ID | Tool | Finding / Warning | Severity | Location | Recommendation |
| :--- | :--- | :--- | :--- | :--- | :--- |
| AUTO-01 | cargo-audit | Vulnerable crate version in dependency tree | Medium | `Cargo.lock` | Run `cargo update` or bump dependency version |
| AUTO-02 | clippy | Unchecked `unwrap()` on Option/Result | Low | `src/lib.rs#L85` | Replace `.unwrap()` with `ok_or(ErrorCode::EmptyAccount)?` |
| AUTO-03 | soteria | Potential account reinitialization vulnerability | High | `src/processor.rs#L12` | Enforce initialization check or check account lamports |

---

## Save Instructions
Aggregate the tool execution status, findings list, and any raw outputs, and write the file to `audit/scan-findings.md`.
