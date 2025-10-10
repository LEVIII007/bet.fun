use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::errors::BettingError;
use crate::state::{Config, Market, UserBet, Vault};

#[derive(Accounts)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        seeds = [b"market", market.market_index.to_le_bytes().as_ref()],
        bump = market.bump,
        has_one = vault,
        has_one = config,
        constraint = market.mint == user_token_account.mint @ BettingError::Unauthorized,
        constraint = market.vault_token_account == vault_token_account.key() @ BettingError::Unauthorized,
    )]
    pub market: Account<'info, Market>,
    #[account(
        mut,
        seeds = [b"vault", market.key().as_ref()],
        bump = vault.bump,
    )]
    pub vault: Account<'info, Vault>,
    #[account(mut, constraint = user_token_account.owner == user.key())]
    pub user_token_account: Account<'info, TokenAccount>,
    #[account(mut, constraint = vault_token_account.owner == market.vault)]
    pub vault_token_account: Account<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + UserBet::LEN,
        seeds = [b"user_bet", user.key().as_ref(), market.key().as_ref()],
        bump
    )]
    pub user_bet: Account<'info, UserBet>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<PlaceBet>, option_index: u8, amount: u64) -> Result<()> {
    require!(amount > 0, BettingError::InvalidBetAmount);

    let market = &mut ctx.accounts.market;
    let vault = &mut ctx.accounts.vault;
    let user_bet = &mut ctx.accounts.user_bet;
    let config = &ctx.accounts.config;

    require!(!market.closed, BettingError::AlreadyClosed);
    require!(!market.settled, BettingError::AlreadySettled);
    let clock = Clock::get()?;
    require!(
        clock.unix_timestamp < market.deadline,
        BettingError::DeadlinePassed
    );

    let option_index_usize = option_index as usize;
    require!(
        option_index_usize < market.options.len(),
        BettingError::InvalidOptionIndex
    );

    let fee = amount
        .checked_mul(config.fee_bps as u64)
        .and_then(|v| v.checked_div(10_000))
        .ok_or(BettingError::NumericalOverflow)?;
    require!(amount > fee, BettingError::InvalidBetAmount);
    let net_amount = amount
        .checked_sub(fee)
        .ok_or(BettingError::NumericalOverflow)?;

    let cpi_accounts = Transfer {
        from: ctx.accounts.user_token_account.to_account_info(),
        to: ctx.accounts.vault_token_account.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::transfer(cpi_ctx, amount)?;

    if user_bet.user == Pubkey::default() {
        user_bet.user = ctx.accounts.user.key();
        user_bet.market = market.key();
        user_bet.option_index = option_index;
        user_bet.claimed = false;
        let (_pda, bump) = Pubkey::find_program_address(
            &[
                b"user_bet",
                ctx.accounts.user.key().as_ref(),
                market.key().as_ref(),
            ],
            ctx.program_id,
        );
        user_bet.bump = bump;
    } else {
        require!(
            user_bet.option_index == option_index,
            BettingError::InvalidOptionIndex
        );
    }

    user_bet.amount = user_bet
        .amount
        .checked_add(net_amount)
        .ok_or(BettingError::NumericalOverflow)?;

    if vault.total_staked_per_option.len() < market.options.len() {
        vault
            .total_staked_per_option
            .resize(market.options.len(), 0);
    }

    vault.total_staked_per_option[option_index_usize] = vault.total_staked_per_option
        [option_index_usize]
        .checked_add(net_amount)
        .ok_or(BettingError::NumericalOverflow)?;
    vault.total_staked = vault
        .total_staked
        .checked_add(net_amount)
        .ok_or(BettingError::NumericalOverflow)?;
    vault.fee_accrued = vault
        .fee_accrued
        .checked_add(fee)
        .ok_or(BettingError::NumericalOverflow)?;

    Ok(())
}
