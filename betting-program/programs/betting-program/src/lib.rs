pub mod errors;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
use instructions::*;

#[program]
pub mod betting_program {
    use super::*;

    pub fn initialize_config(ctx: Context<InitializeConfig>, fee_bps: u16) -> Result<()> {
        initialize_config::handler(ctx, fee_bps)
    }

    pub fn create_market(
        ctx: Context<CreateMarket>,
        market_seed: u64,
        question: String,
        options: Vec<String>,
        deadline: i64,
    ) -> Result<()> {
        create_market::handler(ctx, market_seed, question, options, deadline)
    }

    pub fn place_bet(ctx: Context<PlaceBet>, option_index: u8, amount: u64) -> Result<()> {
        place_bet::handler(ctx, option_index, amount)
    }

    pub fn settle_market(ctx: Context<SettleMarket>, winning_option: u8) -> Result<()> {
        settle_market::handler(ctx, winning_option)
    }

    pub fn claim_reward(ctx: Context<ClaimReward>) -> Result<()> {
        claim_reward::handler(ctx)
    }

    pub fn close_market(ctx: Context<CloseMarket>) -> Result<()> {
        close_market::handler(ctx)
    }
}
