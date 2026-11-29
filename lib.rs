
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{
        self,
        Burn,
        Mint,
        MintTo,
        Token,
        TokenAccount,
        TransferChecked,
    },
};

declare_id!("4kARV2uzCVH7j5LsKQ3dabgwaf4WgnVE885jaQsptUGm");

#[program]
pub mod liquidity_vault {
    use super::*;

    // WEEK 8: Initialize Vault
    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;

        vault.admin = ctx.accounts.admin.key();
        vault.token_mint = Pubkey::default();
        vault.share_mint = Pubkey::default();
        vault.total_deposited = 0;

        msg!("Liquidity Vault initialized");
        Ok(())
    }

    // WEEK 8: Create User Card
    pub fn create_user_card(ctx: Context<CreateUserCard>) -> Result<()> {
        let card = &mut ctx.accounts.user_card;

        card.owner = ctx.accounts.user.key();
        card.deposited_amount = 0;

        msg!("User card created");
        Ok(())
    }

    // WEEK 8: Initialize SPL Token Accounts
    pub fn initialize_token_accounts(
        ctx: Context<InitializeTokenAccounts>,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.vault;

        vault.token_mint = ctx.accounts.asset_mint.key();
        vault.share_mint = ctx.accounts.share_mint.key();

        msg!("Asset Mint: {}", vault.token_mint);
        msg!("Share Mint: {}", vault.share_mint);
        msg!("Token Vault: {}", ctx.accounts.token_vault.key());

        Ok(())
    }

    // WEEK 9: Deposit SPL Tokens and Mint Shares
    pub fn deposit(
        ctx: Context<Deposit>,
        amount: u64,
    ) -> Result<()> {
        require!(amount > 0, VaultError::ZeroDeposit);

        let total_deposited = ctx.accounts.vault.total_deposited;
        let total_shares = ctx.accounts.share_mint.supply;

        let shares = if total_deposited == 0 || total_shares == 0 {
            amount
        } else {
            let calculated = (amount as u128)
                .checked_mul(total_shares as u128)
                .ok_or(VaultError::MathOverflow)?
                .checked_div(total_deposited as u128)
                .ok_or(VaultError::MathOverflow)?;

            u64::try_from(calculated)
                .map_err(|_| error!(VaultError::MathOverflow))?
        };

        require!(shares > 0, VaultError::ZeroShares);

        // CPI: TransferChecked from user to Vault
        let transfer_accounts = TransferChecked {
            from: ctx.accounts.user_token_account.to_account_info(),
            mint: ctx.accounts.asset_mint.to_account_info(),
            to: ctx.accounts.token_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };

        let transfer_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            transfer_accounts,
        );

        token::transfer_checked(
            transfer_ctx,
            amount,
            ctx.accounts.asset_mint.decimals,
        )?;

        // CPI: MintTo using Vault PDA authority
        let bump = [ctx.bumps.vault];
        let signer_seeds: &[&[u8]] = &[b"vault", &bump];
        let signer = &[signer_seeds];

        let mint_accounts = MintTo {
            mint: ctx.accounts.share_mint.to_account_info(),
            to: ctx.accounts.user_share_account.to_account_info(),
            authority: ctx.accounts.vault.to_account_info(),
        };

        let mint_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            mint_accounts,
            signer,
        );

        token::mint_to(mint_ctx, shares)?;

        // Update accounting
        let vault = &mut ctx.accounts.vault;
        vault.total_deposited = vault.total_deposited
            .checked_add(amount)
            .ok_or(VaultError::MathOverflow)?;

        let card = &mut ctx.accounts.user_card;
        card.deposited_amount = card.deposited_amount
            .checked_add(amount)
            .ok_or(VaultError::MathOverflow)?;

        msg!("Deposit successful!");
        msg!("Deposited: {}", amount);
        msg!("Shares minted: {}", shares);

        Ok(())
    }

    // WEEK 10: Withdraw Assets and Burn Shares
    pub fn withdraw(
        ctx: Context<Withdraw>,
        shares: u64,
    ) -> Result<()> {
        require!(shares > 0, VaultError::ZeroWithdraw);

        let total_shares = ctx.accounts.share_mint.supply;
        let total_deposited = ctx.accounts.vault.total_deposited;

        require!(total_shares > 0, VaultError::NoShares);
        require!(total_deposited > 0, VaultError::EmptyVault);

        // Calculate assets returned to user
        let amount = (shares as u128)
            .checked_mul(total_deposited as u128)
            .ok_or(VaultError::MathOverflow)?
            .checked_div(total_shares as u128)
            .ok_or(VaultError::MathOverflow)?;

        let amount = u64::try_from(amount)
            .map_err(|_| error!(VaultError::MathOverflow))?;

        require!(amount > 0, VaultError::ZeroWithdrawAmount);
        require!(shares <= total_shares, VaultError::InsufficientShares);

        // CPI 1: Burn user's Share Tokens
        // User signs this operation.
        let burn_accounts = Burn {
            mint: ctx.accounts.share_mint.to_account_info(),
            from: ctx.accounts.user_share_account.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };

        let burn_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            burn_accounts,
        );

        token::burn(burn_ctx, shares)?;

        // CPI 2: Transfer assets from Vault to user
        // Vault PDA signs using its program-derived seeds.
        let bump = [ctx.bumps.vault];
        let signer_seeds: &[&[u8]] = &[b"vault", &bump];
        let signer = &[signer_seeds];

        let transfer_accounts = TransferChecked {
            from: ctx.accounts.token_vault.to_account_info(),
            mint: ctx.accounts.asset_mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.vault.to_account_info(),
        };

        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_accounts,
            signer,
        );

        token::transfer_checked(
            transfer_ctx,
            amount,
            ctx.accounts.asset_mint.decimals,
        )?;

        // Update Vault accounting
        let vault = &mut ctx.accounts.vault;
        vault.total_deposited = vault.total_deposited
            .checked_sub(amount)
            .ok_or(VaultError::MathOverflow)?;

        // Update User Card accounting
        let card = &mut ctx.accounts.user_card;
        card.deposited_amount = card.deposited_amount
            .checked_sub(amount)
            .ok_or(VaultError::InsufficientUserDeposit)?;

        msg!("Withdraw successful!");
        msg!("Shares burned: {}", shares);
        msg!("Assets returned: {}", amount);

        Ok(())
    }
}

// ------------------------------------
// ACCOUNT STRUCTURES
// ------------------------------------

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

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"vault"],
        bump
    )]
    pub vault: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [b"user", user.key().as_ref()],
        bump,
        constraint = user_card.owner == user.key()
    )]
    pub user_card: Account<'info, UserCard>,

    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut, address = vault.token_mint)]
    pub asset_mint: Account<'info, Mint>,

    #[account(
        mut,
        address = vault.share_mint,
        mint::authority = vault
    )]
    pub share_mint: Account<'info, Mint>,

    #[account(
        mut,
        token::mint = asset_mint,
        token::authority = user
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = asset_mint,
        associated_token::authority = vault
    )]
    pub token_vault: Account<'info, TokenAccount>,

    #[account(
    mut,
    associated_token::mint = share_mint,
    associated_token::authority = user
)]
pub user_share_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

// WEEK 10: Withdraw Accounts
#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"vault"],
        bump
    )]
    pub vault: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [b"user", user.key().as_ref()],
        bump,
        constraint = user_card.owner == user.key()
    )]
    pub user_card: Account<'info, UserCard>,

    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        address = vault.token_mint
    )]
    pub asset_mint: Account<'info, Mint>,

    #[account(
        mut,
        address = vault.share_mint,
        mint::authority = vault
    )]
    pub share_mint: Account<'info, Mint>,

    #[account(
        mut,
        token::mint = share_mint,
        token::authority = user
    )]
    pub user_share_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = asset_mint,
        associated_token::authority = vault
    )]
    pub token_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = asset_mint,
        token::authority = user
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

// ------------------------------------
// STATE
// ------------------------------------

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

// ------------------------------------
// ERRORS
// ------------------------------------

#[error_code]
pub enum VaultError {
    #[msg("Deposit amount must be greater than zero")]
    ZeroDeposit,

    #[msg("Mathematical calculation overflow")]
    MathOverflow,

    #[msg("Calculated share amount is zero")]
    ZeroShares,

    #[msg("Withdraw shares must be greater than zero")]
    ZeroWithdraw,

    #[msg("Vault has no shares")]
    NoShares,

    #[msg("Vault has no deposited assets")]
    EmptyVault,

    #[msg("Calculated withdraw amount is zero")]
    ZeroWithdrawAmount,

    #[msg("Insufficient shares")]
    InsufficientShares,

    #[msg("User deposited amount is insufficient for this withdrawal")]
    InsufficientUserDeposit,
}
