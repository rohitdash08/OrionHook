use anchor_lang::prelude::*;

// Placeholder program ID; update via Anchor.toml/declare_id during deploy
declare_id!("6bPRnLaCGpRkeHWyk4cSboWUevR9WiKw1dGLWYhLaaFq");

// This program acts as a minimal Transfer Hook for Token-2022, exposing a pre-transfer
// entry that can be invoked by the Token-2022 program. For demo, we model calls explicitly
// instead of integrating the full token-2022 CPI interface. The logic: both sender and
// recipient must be whitelisted in the Registry.

#[program]
pub mod whitelist_hook {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let reg = &mut ctx.accounts.registry;
        reg.owner = ctx.accounts.owner.key();
        reg.bump = *ctx.bumps.get("registry").ok_or(HookError::BumpNotFound)?;
        Ok(())
    }

    pub fn set_entry(ctx: Context<SetEntry>, user: Pubkey, allowed: bool) -> Result<()> {
        require_keys_eq!(ctx.accounts.registry.owner, ctx.accounts.owner.key(), HookError::NotOwner);
        let entry = &mut ctx.accounts.entry;
        entry.user = user;
        entry.allowed = allowed;
        entry.bump = *ctx.bumps.get("entry").ok_or(HookError::BumpNotFound)?;
        Ok(())
    }

    // Simulate Token-2022 calling this before transfer; real integration would match the
    // token-2022 hook CPI interface. For tests, we call it directly.
    pub fn pre_transfer(ctx: Context<PreTransfer>, _mint: Pubkey, from: Pubkey, to: Pubkey, _amount: u64) -> Result<()> {
        require!(ctx.accounts.sender.allowed && ctx.accounts.recipient.allowed, HookError::NotWhitelisted);
        require_keys_eq!(ctx.accounts.sender.user, from, HookError::SenderMismatch);
        require_keys_eq!(ctx.accounts.recipient.user, to, HookError::RecipientMismatch);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = owner, seeds=[b"registry"], bump, space = 8 + Registry::SIZE)]
    pub registry: Account<'info, Registry>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetEntry<'info> {
    #[account(mut, seeds=[b"registry"], bump = registry.bump)]
    pub registry: Account<'info, Registry>,
    #[account(init_if_needed, payer = owner, seeds=[b"entry", registry.key().as_ref(), user.as_ref()], bump, space = 8 + Entry::SIZE)]
    pub entry: Account<'info, Entry>,
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: provided as instruction arg for PDA seeds
    pub user: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PreTransfer<'info> {
    #[account(seeds=[b"registry"], bump = registry.bump)]
    pub registry: Account<'info, Registry>,
    #[account(seeds=[b"entry", registry.key().as_ref(), sender.user.as_ref()], bump = sender.bump)]
    pub sender: Account<'info, Entry>,
    #[account(seeds=[b"entry", registry.key().as_ref(), recipient.user.as_ref()], bump = recipient.bump)]
    pub recipient: Account<'info, Entry>,
}

#[account]
pub struct Registry { pub owner: Pubkey, pub bump: u8 }
impl Registry { pub const SIZE: usize = 32 + 1; }

#[account]
pub struct Entry { pub user: Pubkey, pub allowed: bool, pub bump: u8 }
impl Entry { pub const SIZE: usize = 32 + 1 + 1; }

#[error_code]
pub enum HookError {
    #[msg("Not contract owner")] NotOwner,
    #[msg("User not whitelisted")] NotWhitelisted,
    #[msg("Sender mismatch")] SenderMismatch,
    #[msg("Recipient mismatch")] RecipientMismatch,
    #[msg("Bump not found")] BumpNotFound,
}
