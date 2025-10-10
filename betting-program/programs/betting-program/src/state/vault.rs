use anchor_lang::prelude::*;

#[account]
pub struct Vault {
    pub market: Pubkey,
    pub bump: u8,
    pub total_staked_per_option: Vec<u64>,
    pub total_staked: u64,
    pub fee_accrued: u64,
}

impl Vault {
    pub fn len(option_count: usize) -> usize {
        let option_space = 4 + option_count * 8; // Vec prefix + u64 per option
        let pubkey_space = 32;
        let numeric_space = 1 + 8 + 8; // bump + total_staked + fee_accrued
        pubkey_space + numeric_space + option_space
    }
}
