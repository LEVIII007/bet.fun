use anchor_lang::prelude::*;

#[account]
pub struct Market {
    pub question: String,
    pub options: Vec<String>,
    pub creator: Pubkey,
    pub vault: Pubkey,
    pub vault_token_account: Pubkey,
    pub mint: Pubkey,
    pub config: Pubkey,
    pub market_index: u64,
    pub deadline: i64,
    pub settled: bool,
    pub closed: bool,
    pub winning_option: u8,
    pub bump: u8,
}

impl Market {
    pub const MAX_OPTIONS: usize = 8;
    pub const MAX_OPTION_LEN: usize = 64;
    pub const MAX_QUESTION_LEN: usize = 256;

    pub const fn len() -> usize {
        let question_space = 4 + Self::MAX_QUESTION_LEN; // Vec prefix + data
        let option_space_per = 4 + Self::MAX_OPTION_LEN;
        let options_space = 4 + Self::MAX_OPTIONS * option_space_per; // Vec prefix + items
        let pubkeys_space = 32 * 5; // creator, vault, vault_token_account, mint, config
        let numeric_space = 8 + 8; // market_index + deadline
        let flags_space = 1 + 1 + 1 + 1; // settled, closed, winning_option, bump
        question_space + options_space + pubkeys_space + numeric_space + flags_space
    }
}
