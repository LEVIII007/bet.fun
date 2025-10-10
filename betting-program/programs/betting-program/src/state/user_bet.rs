use anchor_lang::prelude::*;

#[account]
pub struct UserBet {
    pub user: Pubkey,
    pub market: Pubkey,
    pub option_index: u8,
    pub amount: u64,
    pub claimed: bool,
    pub bump: u8,
}

impl UserBet {
    pub const LEN: usize = 32 + 32 + 1 + 8 + 1 + 1;
}
