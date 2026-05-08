use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;
use spl_tlv_account_resolution::{
    account::ExtraAccountMeta, seeds::Seed, state::ExtraAccountMetaList,
};
use spl_transfer_hook_interface::instruction::ExecuteInstruction;

#[derive(Accounts)]
pub struct InitializeExtraAccountMetaList<'info> {
    #[account(mut)]
    payer: Signer<'info>,

    /// CHECK: ExtraAccountMetaList Account, must use these seeds
    #[account(
        init,
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump,
        space = ExtraAccountMetaList::size_of(
            InitializeExtraAccountMetaList::extra_account_metas()?.len()
        ).unwrap(),
        payer = payer
    )]
    pub extra_account_meta_list: AccountInfo<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeExtraAccountMetaList<'info> {
    pub fn initialize_transfer_hook(&mut self) -> Result<()> {
        let extras = Self::extra_account_metas()?;
        ExtraAccountMetaList::init::<ExecuteInstruction>(
            &mut self.extra_account_meta_list.try_borrow_mut_data()?,
            &extras,
        )
        .unwrap();
        Ok(())
    }

    pub fn extra_account_metas() -> Result<Vec<ExtraAccountMeta>> {
        // Register the per-owner whitelist entry PDA at
        //   seeds = [b"whitelist", source_owner.as_ref()]
        // Token-2022 invokes the hook with the standard accounts:
        //   0: source token, 1: mint, 2: destination token, 3: source owner
        // so AccountKey { index: 3 } resolves to the source owner at transfer time.
        Ok(vec![ExtraAccountMeta::new_with_seeds(
            &[
                Seed::Literal {
                    bytes: b"whitelist".to_vec(),
                },
                Seed::AccountKey { index: 3 },
            ],
            false,
            false,
        )
        .unwrap()])
    }
}

// extra_account_metas(): switched from ExtraAccountMeta::new_with_pubkey (a fixed pubkey, embedded once at hook init) to ExtraAccountMeta::new_with_seeds with two seed segments:
// Seed::Literal { bytes: b"whitelist".to_vec() } — matches the literal seed used in add_to_whitelist, remove_from_whitelist, and transfer_hook.
// Seed::AccountKey { index: 3 } — at transfer time, Token-2022 substitutes account #3 from the CPI account list, which by the SPL transfer-hook standard is the source owner.
