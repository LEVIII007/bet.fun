use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::errors::BettingError;
use crate::state::{Config, Market, UserBet, Vault};

#[derive(Accounts)]
pub struct ClaimReward<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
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
    #[account(
        mut,
        seeds = [b"user_bet", user.key().as_ref(), market.key().as_ref()],
        bump = user_bet.bump,
        constraint = user_bet.user == user.key() @ BettingError::Unauthorized,
        constraint = user_bet.market == market.key() @ BettingError::Unauthorized,
    )]
    pub user_bet: Account<'info, UserBet>,
    #[account(mut, constraint = user_token_account.owner == user.key(), constraint = user_token_account.mint == market.mint @ BettingError::Unauthorized)]
    pub user_token_account: Account<'info, TokenAccount>,
    #[account(
        mut,
        constraint = vault_token_account.owner == market.vault,
        constraint = vault_token_account.key() == market.vault_token_account @ BettingError::Unauthorized,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ClaimReward>) -> Result<()> {
    let market = &mut ctx.accounts.market;
    let vault = &mut ctx.accounts.vault;
    let user_bet = &mut ctx.accounts.user_bet;

    require!(market.settled, BettingError::NotSettled);
    require!(!user_bet.claimed, BettingError::BetAlreadyClaimed);
    require!(
        user_bet.option_index == market.winning_option,
        BettingError::NoWinnings
    );

    let winning_index = market.winning_option as usize;
    if vault.total_staked_per_option.len() < market.options.len() {
        vault
            .total_staked_per_option
            .resize(market.options.len(), 0);
    }

    let winning_pool = vault.total_staked_per_option[winning_index];
    require!(winning_pool > 0, BettingError::NoWinnings);

    let payout = user_bet
        .amount
        .checked_mul(vault.total_staked)
        .and_then(|v| v.checked_div(winning_pool))
        .ok_or(BettingError::NumericalOverflow)?;
    require!(payout > 0, BettingError::NoWinnings);
    require!(
        ctx.accounts.vault_token_account.amount >= payout,
        BettingError::InsufficientVaultBalance
    );

    let seeds = &[b"vault", market.key().as_ref(), &[vault.bump]];
    let signer_seeds = &[&seeds[..]];
    let cpi_accounts = Transfer {
        from: ctx.accounts.vault_token_account.to_account_info(),
        to: ctx.accounts.user_token_account.to_account_info(),
        authority: ctx.accounts.vault.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );
    token::transfer(cpi_ctx, payout)?;

    vault.total_staked_per_option[winning_index] = vault.total_staked_per_option[winning_index]
        .checked_sub(user_bet.amount)
        .ok_or(BettingError::NumericalOverflow)?;
    vault.total_staked = vault
        .total_staked
        .checked_sub(payout)
        .ok_or(BettingError::NumericalOverflow)?;

    user_bet.claimed = true;
    user_bet.amount = 0;

    Ok(())
}
