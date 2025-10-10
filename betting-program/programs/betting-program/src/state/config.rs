use anchor_lang::prelude::*;

#[account]
pub struct Config {
    pub admin: Pubkey,
    pub fee_bps: u16,
    pub is_initialized: bool,
    pub bump: u8,
    pub market_count: u64,
}

impl Config {
    pub const LEN: usize = 32 + 2 + 1 + 1 + 8;
    pub const MAX_FEE_BPS: u16 = 1_000; // 10%
}
