use anchor_lang::prelude::*;

use crate::errors::BettingError;
use crate::state::Config;

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + Config::LEN,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, Config>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeConfig>, fee_bps: u16) -> Result<()> {
    require!(fee_bps <= Config::MAX_FEE_BPS, BettingError::FeeTooHigh);

    let config = &mut ctx.accounts.config;
    require!(
        !config.is_initialized,
        BettingError::ConfigAlreadyInitialized
    );

    config.admin = ctx.accounts.admin.key();
    config.fee_bps = fee_bps;
    config.is_initialized = true;
    config.bump = ctx.bumps.config;
    config.market_count = 0;

    Ok(())
}
