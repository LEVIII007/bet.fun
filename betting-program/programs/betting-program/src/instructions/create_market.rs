use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::errors::BettingError;
use crate::state::{Config, Market, Vault};

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(mut, seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = creator,
    seeds = [b"market", market_seed.to_le_bytes().as_ref()],
        bump,
        space = 8 + Market::len()
    )]
    pub market: Account<'info, Market>,
    #[account(
        init,
        payer = creator,
        seeds = [b"vault", market.key().as_ref()],
        bump,
        space = 8 + Vault::len(Market::MAX_OPTIONS)
    )]
    pub vault: Account<'info, Vault>,
    pub mint: Account<'info, Mint>,
    #[account(
        init,
        payer = creator,
        associated_token::mint = mint,
        associated_token::authority = vault
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    ctx: Context<CreateMarket>,
    market_seed: u64,
    question: String,
    options: Vec<String>,
    deadline: i64,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let market = &mut ctx.accounts.market;
    let vault = &mut ctx.accounts.vault;

    require!(config.is_initialized, BettingError::Unauthorized);
    require!(options.len() >= 2, BettingError::NotEnoughOptions);
    require!(
        options.len() <= Market::MAX_OPTIONS,
        BettingError::TooManyOptions
    );
    require!(
        question.as_bytes().len() <= Market::MAX_QUESTION_LEN,
        BettingError::QuestionTooLong
    );

    for option in options.iter() {
        require!(
            option.as_bytes().len() <= Market::MAX_OPTION_LEN,
            BettingError::OptionTooLong
        );
    }

    let clock = Clock::get()?;
    require!(
        deadline > clock.unix_timestamp,
        BettingError::InvalidDeadline
    );

    let market_index = market_seed;

    market.question = question;
    market.options = options.clone();
    market.creator = ctx.accounts.creator.key();
    market.vault = vault.key();
    market.vault_token_account = ctx.accounts.vault_token_account.key();
    market.mint = ctx.accounts.mint.key();
    market.config = config.key();
    market.market_index = market_index;
    market.deadline = deadline;
    market.settled = false;
    market.closed = false;
    market.winning_option = 0;
    market.bump = ctx.bumps.market;

    vault.market = market.key();
    vault.bump = ctx.bumps.vault;
    vault.total_staked_per_option = vec![0; options.len()];
    vault.total_staked = 0;
    vault.fee_accrued = 0;

    config.market_count = config
        .market_count
        .checked_add(1)
        .ok_or(BettingError::NumericalOverflow)?;

    Ok(())
}
