use anchor_lang::prelude::*;

// #[account]
// pub struct Whitelist {
//     pub address: Vec<Pubkey>,
//     pub bump: u8,
// }

#[account]
#[derive(InitSpace)]
pub struct WhitelistConfig {
    pub admin: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct WhitelistEntry {
    pub bump: u8,
}
