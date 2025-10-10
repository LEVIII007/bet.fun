use anchor_lang::prelude::*;

use crate::errors::BettingError;
use crate::state::{Config, Market};

#[derive(Accounts)]
pub struct CloseMarket<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        seeds = [b"market", market.market_index.to_le_bytes().as_ref()],
        bump = market.bump,
        has_one = config,
    )]
    pub market: Account<'info, Market>,
}

pub fn handler(ctx: Context<CloseMarket>) -> Result<()> {
    let authority = ctx.accounts.authority.key();
    let config = &ctx.accounts.config;
    let market = &mut ctx.accounts.market;

    let can_close = authority == config.admin || authority == market.creator;
    require!(can_close, BettingError::Unauthorized);

    let clock = Clock::get()?;
    require!(
        clock.unix_timestamp >= market.deadline,
        BettingError::DeadlineNotReached
    );

    if market.closed {
        return err!(BettingError::AlreadyClosed);
    }

    market.closed = true;

    Ok(())
}
