use anchor_lang::prelude::*;
use anchor_spl::token::Token;

#[program]
pub mod escrow {
    use super::*;

    // VULN 1: Missing signer check
    pub fn initialize(ctx: Context<Initialize>, amount: u64) -> Result<()> {
        ctx.accounts.escrow.amount = amount; // No check if signer authorized!
        Ok(())
    }

    // VULN 2: Unchecked arithmetic
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        ctx.accounts.escrow.balance = ctx.accounts.escrow.balance + amount; // Overflow!
        Ok(())
    }

    // VULN 3: PDA seed doesn't include user
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        // PDA derived as just ["escrow"] — collision risk!
        ctx.accounts.escrow.balance -= amount; // Underflow if amount > balance
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    pub escrow: Account<'info, Escrow>,
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub escrow: Account<'info, Escrow>,
    pub user: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub escrow: Account<'info, Escrow>,
    pub user: Signer<'info>,
}

#[account]
pub struct Escrow {
    pub amount: u64,
    pub balance: u64,
}
