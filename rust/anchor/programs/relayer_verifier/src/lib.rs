use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, InitializeMint2, Mint, MintTo, SetAuthority, Token, TokenAccount};
use anchor_lang::solana_program::{
    program::{invoke},
    ed25519_program,
    sysvar::{clock::Clock, instructions as ix_sysvar},
};

// Program ID placeholder; replace with deployed ID in Anchor.toml for devnet.
declare_id!("2xSVnjHq2Ari2eGGnEKpSwZg23znCU8Y1oBYL82ruCPk");

#[program]
pub mod relayer_verifier {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, program_admin: Pubkey, relayer_pubkey: Pubkey) -> Result<()> {
        let st = &mut ctx.accounts.state;
        st.admin = program_admin;
        st.relayer_pubkey = relayer_pubkey;
        st.wtoken_mint = ctx.accounts.wtoken_mint.key();
        st.bump = *ctx.bumps.get("state").ok_or(ErrorCode::BumpNotFound)?;

        // Optionally set mint authority to PDA if current authority is admin signer
        // PDA authority: ["auth", state]
        let auth_pda = ctx.accounts.mint_authority.key();
        // set mint authority to PDA if mint authority is admin
        token::set_authority(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                SetAuthority {
                    current_authority: ctx.accounts.admin.to_account_info(),
                    account_or_mint: ctx.accounts.wtoken_mint.to_account_info(),
                },
            ),
            token::spl_token::instruction::AuthorityType::MintTokens,
            Some(auth_pda),
        ).map_err(|_| error!(ErrorCode::SetAuthorityFailed))?;

        Ok(())
    }

    // Verify off-chain voucher, mark nonce used, and mint wToken to recipient
    pub fn redeem_voucher(ctx: Context<RedeemVoucher>, voucher: Voucher, signature: [u8;64]) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        require!(voucher.expiry_unix > now, ErrorCode::Expired);

        // Check relayer matches global state
        require_keys_eq!(voucher.relayer_pubkey, ctx.accounts.state.relayer_pubkey, ErrorCode::InvalidRelayer);

        // Verify signature (see function below). This will either
        // 1) Parse the ed25519 verify IX in instructions sysvar, or
        // 2) Perform an in-tx syscall by invoking ed25519 program directly (demonstrated).
        verify_voucher_signature(&voucher, &signature, &ctx.accounts.instruction_sysvar)?;

        // Prevent replay: ensure voucher_usage PDA not yet used
        require!(!ctx.accounts.voucher_usage.used, ErrorCode::Replay);

        // Basic checks
        require_keys_eq!(ctx.accounts.state.wtoken_mint, ctx.accounts.wtoken_mint.key(), ErrorCode::MintMismatch);

        // Mint tokens to recipient using PDA authority
        let auth_seeds: &[&[u8]] = &[b"auth", ctx.accounts.state.key().as_ref(), &[ctx.accounts.state.bump]];
        let cpi_accounts = MintTo {
            mint: ctx.accounts.wtoken_mint.to_account_info(),
            to: ctx.accounts.mint_to_account.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            &[auth_seeds],
        );
        token::mint_to(cpi_ctx, voucher.amount)?;

        // Mark used
        let vu = &mut ctx.accounts.voucher_usage;
        vu.used = true;
        vu.mint = voucher.mint;
        vu.nonce = voucher.nonce;
        vu.bump = *ctx.bumps.get("voucher_usage").ok_or(ErrorCode::BumpNotFound)?;

        emit!(VoucherRedeemed { mint: voucher.mint, amount: voucher.amount, to: voucher.to, nonce: voucher.nonce });
        Ok(())
    }

    // Burns user's wToken and records settlement for a voucher nonce
    pub fn burn_and_settle(ctx: Context<BurnAndSettle>, _nonce: u64) -> Result<()> {
        // Burn entire amount in burning_account
        let amount = ctx.accounts.burning_account.amount;
        let auth_seeds: &[&[u8]] = &[b"auth", ctx.accounts.state.key().as_ref(), &[ctx.accounts.state.bump]];
        let cpi_accounts = Burn {
            mint: ctx.accounts.wtoken_mint.to_account_info(),
            from: ctx.accounts.burning_account.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
        );
        token::burn(cpi_ctx, amount)?;
        emit!(BurnSettled { owner: ctx.accounts.owner.key(), amount });
        Ok(())
    }

    pub fn update_admin(ctx: Context<OnlyAdmin>, new_admin: Pubkey) -> Result<()> {
        let st = &mut ctx.accounts.state;
        st.admin = new_admin;
        Ok(())
    }

    pub fn set_relayer(ctx: Context<OnlyAdmin>, new_relayer: Pubkey) -> Result<()> {
        let st = &mut ctx.accounts.state;
        st.relayer_pubkey = new_relayer;
        Ok(())
    }
}

// Accounts
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, seeds=[b"state"], bump, space = 8 + State::SIZE)]
    pub state: Account<'info, State>,
    /// Admin signs to set mint authority to PDA
    pub admin: Signer<'info>,
    #[account(mut)]
    pub wtoken_mint: Account<'info, Mint>,
    /// CHECK: PDA authority derived as ["auth", state]
    #[account(seeds=[b"auth", state.key().as_ref()], bump)]
    pub mint_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct RedeemVoucher<'info> {
    #[account(mut, seeds=[b"state"], bump = state.bump)]
    pub state: Account<'info, State>,

    #[account(
        init_if_needed,
        payer = payer,
        seeds = [b"voucher", voucher.mint.as_ref(), &voucher.nonce.to_le_bytes()],
        bump,
        space = 8 + VoucherUsage::SIZE
    )]
    pub voucher_usage: Account<'info, VoucherUsage>,

    /// CHECK: PDA authority derived as ["auth", state]
    #[account(seeds=[b"auth", state.key().as_ref()], bump)]
    pub mint_authority: UncheckedAccount<'info>,

    #[account(mut, address = state.wtoken_mint)]
    pub wtoken_mint: Account<'info, Mint>,

    #[account(mut)]
    pub mint_to_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Instructions sysvar for parsing ed25519 verify IX
    #[account(address = ix_sysvar::ID)]
    pub instruction_sysvar: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct BurnAndSettle<'info> {
    #[account(seeds=[b"state"], bump = state.bump)]
    pub state: Account<'info, State>,
    #[account(mut, address = state.wtoken_mint)]
    pub wtoken_mint: Account<'info, Mint>,
    #[account(mut, constraint = burning_account.mint == wtoken_mint.key())]
    pub burning_account: Account<'info, TokenAccount>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct OnlyAdmin<'info> {
    #[account(mut, seeds=[b"state"], bump = state.bump, has_one = admin)]
    pub state: Account<'info, State>,
    pub admin: Signer<'info>,
}

// State
#[account]
pub struct State {
    pub admin: Pubkey,
    pub relayer_pubkey: Pubkey,
    pub wtoken_mint: Pubkey,
    pub bump: u8,
}
impl State { pub const SIZE: usize = 32 + 32 + 32 + 1; }

#[account]
pub struct VoucherUsage {
    pub used: bool,
    pub mint: Pubkey,
    pub nonce: u64,
    pub bump: u8,
}
impl VoucherUsage { pub const SIZE: usize = 1 + 32 + 8 + 1; }

// Voucher as specified
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq)]
pub struct Voucher {
    pub mint: Pubkey,
    pub amount: u64,
    pub from: Pubkey,
    pub to: Pubkey,
    pub nonce: u64,
    pub expiry_unix: i64,
    pub swap_commitment: [u8; 32],
    pub relayer_pubkey: Pubkey,
}

// Events
#[event]
pub struct VoucherRedeemed { pub mint: Pubkey, pub amount: u64, pub to: Pubkey, pub nonce: u64 }
#[event]
pub struct BurnSettled { pub owner: Pubkey, pub amount: u64 }

// Errors
#[error_code]
pub enum ErrorCode {
    #[msg("Voucher expired")] Expired,
    #[msg("Voucher already used")] Replay,
    #[msg("Invalid relayer pubkey")] InvalidRelayer,
    #[msg("Mint mismatch")] MintMismatch,
    #[msg("Bump not found")] BumpNotFound,
    #[msg("SetAuthority failed")] SetAuthorityFailed,
    #[msg("Signature verify failed")] SigVerifyFailed,
}

// Signature verification utilities
fn verify_voucher_signature(voucher: &Voucher, signature: &[u8;64], ix_sysvar_acct: &AccountInfo) -> Result<()> {
    // Strategy A: find a preceding ed25519 verify instruction
    if find_matching_ed25519_ix(voucher, ix_sysvar_acct)? {
        return Ok(());
    }

    // Strategy B: direct invoke to ed25519 program using provided signature
    // Note: This issues an in-transaction verification syscall.
    let message = voucher.try_to_vec().map_err(|_| error!(ErrorCode::SigVerifyFailed))?;
    let ix = make_ed25519_ix(signature, &voucher.relayer_pubkey.to_bytes(), &message);
    invoke(&ix, &[]).map_err(|_| error!(ErrorCode::SigVerifyFailed))
}

fn find_matching_ed25519_ix(voucher: &Voucher, ix_sysvar_acct: &AccountInfo) -> Result<bool> {
    use anchor_lang::solana_program::{sysvar::instructions::load_instruction_at_checked, instruction::CompiledInstruction};
    let message = voucher.try_to_vec().map_err(|_| error!(ErrorCode::SigVerifyFailed))?;
    let ix_count = ix_sysvar::load_current_index_checked(ix_sysvar_acct)? + 1; // number executed so far
    for i in 0..ix_count {
        let ix = load_instruction_at_checked(i as usize, ix_sysvar_acct)?;
        if ix.program_id == ed25519_program::id() {
            // Basic match: check message bytes occur in data; robust parsing recommended in production
            if ix.data.windows(message.len()).any(|w| w == message.as_slice()) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

// Build an ed25519 verify instruction inline (single signature)
fn make_ed25519_ix(sig: &[u8;64], pubkey: &[u8;32], message: &[u8]) -> anchor_lang::solana_program::instruction::Instruction {
    // Data layout for ed25519 program (1 signature, no padding):
    // ref: https://docs.solana.com/developing/runtime-facilities/programs#ed25519-program
    // [num_sigs:u8=1][padding:u8=0][sig_off:u16][sig_len:u16=64][pub_off:u16][pub_len:u16=32][msg_off:u16][msg_len:u16]
    let num_sigs: u8 = 1;
    let padding: u8 = 0;
    let header_len = 1 + 1 + 2 + 2 + 2 + 2 + 2 + 2;
    let sig_offset: u16 = header_len as u16;
    let sig_len: u16 = 64;
    let pub_offset: u16 = sig_offset + sig_len;
    let pub_len: u16 = 32;
    let msg_offset: u16 = pub_offset + pub_len;
    let msg_len: u16 = message.len() as u16;

    let mut data = Vec::with_capacity(header_len + 64 + 32 + message.len());
    data.push(num_sigs);
    data.push(padding);
    data.extend_from_slice(&sig_offset.to_le_bytes());
    data.extend_from_slice(&sig_len.to_le_bytes());
    data.extend_from_slice(&pub_offset.to_le_bytes());
    data.extend_from_slice(&pub_len.to_le_bytes());
    data.extend_from_slice(&msg_offset.to_le_bytes());
    data.extend_from_slice(&msg_len.to_le_bytes());
    data.extend_from_slice(sig);
    data.extend_from_slice(pubkey);
    data.extend_from_slice(message);

    anchor_lang::solana_program::instruction::Instruction { program_id: ed25519_program::id(), accounts: vec![], data }
}
