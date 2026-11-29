
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

declare_id!("4kARV2uzCVH7j5LsKQ3dabgwaf4WgnVE885jaQsptUGm");

#[program]
pub mod liquidity_vault {
    use super::*;

    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;

        vault.admin = ctx.accounts.admin.key();
        vault.token_mint = Pubkey::default();
        vault.share_mint = Pubkey::default();
        vault.total_deposited = 0;

        msg!("Liquidity Vault initialized");
        Ok(())
    }

    pub fn create_user_card(ctx: Context<CreateUserCard>) -> Result<()> {
        let card = &mut ctx.accounts.user_card;

        card.owner = ctx.accounts.user.key();
        card.deposited_amount = 0;

        msg!("User card created");
        Ok(())
    }

    pub fn initialize_token_accounts(
        ctx: Context<InitializeTokenAccounts>,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;

        vault.token_mint = ctx.accounts.asset_mint.key();
        vault.share_mint = ctx.accounts.share_mint.key();

        msg!("Asset Mint created: {}", vault.token_mint);
        msg!("Share Mint created: {}", vault.share_mint);
        msg!("Token Vault created: {}", ctx.accounts.token_vault.key());

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + VaultState::INIT_SPACE,
        seeds = [b"vault"],
        bump
    )]
    pub vault: Account<'info, VaultState>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateUserCard<'info> {
    #[account(seeds = [b"vault"], bump)]
    pub vault: Account<'info, VaultState>,

    #[account(
        init,
        payer = user,
        space = 8 + UserCard::INIT_SPACE,
        seeds = [b"user", user.key().as_ref()],
        bump
    )]
    pub user_card: Account<'info, UserCard>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeTokenAccounts<'info> {
    #[account(
        mut,
        seeds = [b"vault"],
        bump,
        has_one = admin
    )]
    pub vault: Account<'info, VaultState>,

    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        seeds = [b"asset_mint"],
        bump,
        mint::decimals = 6,
        mint::authority = admin,
        mint::freeze_authority = admin
    )]
    pub asset_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        seeds = [b"share_mint"],
        bump,
        mint::decimals = 6,
        mint::authority = vault,
        mint::freeze_authority = vault
    )]
    pub share_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        associated_token::mint = asset_mint,
        associated_token::authority = vault
    )]
    pub token_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct VaultState {
    pub admin: Pubkey,
    pub token_mint: Pubkey,
    pub share_mint: Pubkey,
    pub total_deposited: u64,
}

#[account]
#[derive(InitSpace)]
pub struct UserCard {
    pub owner: Pubkey,
    pub deposited_amount: u64,
}
