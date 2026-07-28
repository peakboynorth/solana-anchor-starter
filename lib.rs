// programs/solana-contract-starter/src/lib.rs
use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod solana_contract_starter {
    use super::*;

    pub fn initialize_user(ctx: Context<InitializeUser>, data: u64) -> Result<()> {
        let user_account = &mut ctx.accounts.user_account;
        user_account.authority = ctx.accounts.user.key();
        user_account.data = data;
        user_account.bump = ctx.bumps.user_account;
        Ok(())
    }

    pub fn update_data(ctx: Context<UpdateData>, new_data: u64) -> Result<()> {
        let user_account = &mut ctx.accounts.user_account;
        user_account.data = new_data;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeUser<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + 32 + 8 + 1,
        seeds = [b"user", user.key().as_ref()],
        bump
    )]
    pub user_account: Account<'info, UserAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateData<'info> {
    #[account(
        mut,
        has_one = authority @ ErrorCode::UnauthorizedUpdate
    )]
    pub user_account: Account<'info, UserAccount>,
    pub authority: Signer<'info>,
}

#[account]
pub struct UserAccount {
    pub authority: Pubkey,
    pub data: u64,
    pub bump: u8,
}

#[error_code]
pub enum ErrorCode {
    #[msg("You are not authorized to perform this update.")]
    UnauthorizedUpdate,
}
