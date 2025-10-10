use anchor_lang::prelude::*;

use crate::errors::BettingError;
use crate::state::{Config, Market, Vault};

#[derive(Accounts)]
pub struct SettleMarket<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        seeds = [b"market", market.market_index.to_le_bytes().as_ref()],
        bump = market.bump,
        has_one = config,
        has_one = vault,
    )]
    pub market: Account<'info, Market>,
    #[account(
        mut,
        seeds = [b"vault", market.key().as_ref()],
        bump = vault.bump,
    )]
    pub vault: Account<'info, Vault>,
}

pub fn handler(ctx: Context<SettleMarket>, winning_option: u8) -> Result<()> {
    let admin = ctx.accounts.admin.key();
    let config = &ctx.accounts.config;
    let market = &mut ctx.accounts.market;

    require!(admin == config.admin, BettingError::Unauthorized);
    require!(market.closed, BettingError::MarketNotClosed);
    require!(!market.settled, BettingError::AlreadySettled);

    let clock = Clock::get()?;
    require!(
        clock.unix_timestamp >= market.deadline,
        BettingError::DeadlineNotReached
    );

    let winning_index = winning_option as usize;
    require!(
        winning_index < market.options.len(),
        BettingError::InvalidOptionIndex
    );

    market.settled = true;
    market.winning_option = winning_option;

    // Ensure vault vector matches options length
    if ctx.accounts.vault.total_staked_per_option.len() < market.options.len() {
        ctx.accounts
            .vault
            .total_staked_per_option
            .resize(market.options.len(), 0);
    }

    Ok(())
}
