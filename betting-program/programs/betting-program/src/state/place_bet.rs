use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut, has_one = vault)]
    pub market: Account<'info, Market>,

    /// CHECK: PDA vault account
    #[account(mut)]
    pub vault: AccountInfo<'info>,

    #[account(
        init_if_needed,
        payer = user,
        space = 8 + std::mem::size_of::<UserBet>(),
        seeds = [b"user_bet", user.key().as_ref(), market.key().as_ref()],
        bump
    )]
    pub user_bet: Account<'info, UserBet>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<PlaceBet>, option_index: u8, amount: u64) -> Result<()> {
    // Transfer tokens, record bet
    Ok(())
}
