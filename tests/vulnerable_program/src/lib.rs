use anchor_lang::prelude::*;

declare_id("Vulnerable11111111111111111111111111111111");

#[program]
pub mod vulnerable_program {
    use super::*;

    // 1. Missing Signer Check (Access Control)
    // Any user can call this to withdraw administrative fees because admin is not checked as a Signer.
    pub fn withdraw_admin_fees(ctx: Context<WithdrawFees>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let admin = &ctx.accounts.admin; // VULNERABILITY: AccountInfo is read but is_signer check is missing!
        
        **vault.to_account_info().try_borrow_mut_lamports()? -= amount;
        **admin.try_borrow_mut_lamports()? += amount;
        
        Ok(())
    }

    // 2. Unsafe Arithmetic
    // Uses standard multiplication and addition operators which can underflow/overflow.
    pub fn claim_rewards(ctx: Context<ClaimRewards>, reward_rate: u64, duration: u64) -> Result<()> {
        let state = &mut ctx.accounts.staking_state;
        
        // VULNERABILITY: Unsafe multiplication and addition without checked math.
        let rewards = reward_rate * duration;
        state.total_rewards = state.total_rewards + rewards;
        
        Ok(())
    }

    // 3. PDA Derivation Error (Missing Bump Validation)
    // The bump is passed from the client instead of using the canonical bump derived by the program.
    pub fn initialize_pda_vault(ctx: Context<InitVault>, bump: u8) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.bump = bump; // VULNERABILITY: Storing unchecked bump allows user to bypass canonical PDA derivation
        Ok(())
    }

    // 4. Missing CPI validation
    // Directly executes a transfer CPI to a program passed in by the user without checking the target program ID.
    pub fn delegate_transfer(ctx: Context<DelegateTransfer>, amount: u64) -> Result<()> {
        let target_program = &ctx.accounts.target_program; // VULNERABILITY: target_program owner/ID is not checked
        let from = &ctx.accounts.from;
        let to = &ctx.accounts.to;

        // Perform CPI to an arbitrary program
        let cpi_accounts = anchor_lang::solana_program::instruction::Instruction {
            program_id: *target_program.key,
            accounts: vec![
                AccountMeta::new(*from.key, true),
                AccountMeta::new(*to.key, false),
            ],
            data: amount.to_le_bytes().to_vec(),
        };
        anchor_lang::solana_program::program::invoke(&cpi_accounts, &[
            from.to_account_info(),
            to.to_account_info(),
            target_program.to_account_info(),
        ])?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct WithdrawFees<'info> {
    /// CHECK: Unsafe account - not checked as a Signer!
    pub admin: AccountInfo<'info>,
    /// CHECK: Program vault holding fees
    #[account(mut)]
    pub vault: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    #[account(mut)]
    pub staking_state: Account<'info, StakingState>,
}

#[derive(Accounts)]
pub struct InitVault<'info> {
    #[account(mut)]
    pub vault: Account<'info, VaultState>,
}

#[derive(Accounts)]
pub struct DelegateTransfer<'info> {
    /// CHECK: Unchecked CPI target program
    pub target_program: AccountInfo<'info>,
    /// CHECK: Source account
    #[account(mut)]
    pub from: AccountInfo<'info>,
    /// CHECK: Destination account
    #[account(mut)]
    pub to: AccountInfo<'info>,
}

#[account]
pub struct StakingState {
    pub total_rewards: u64,
}

#[account]
pub struct VaultState {
    pub bump: u8,
}
