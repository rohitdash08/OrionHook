use anchor_client::solana_client::rpc_client::RpcClient;
use anchor_client::solana_sdk::{signature::{Keypair, Signer}, transaction::Transaction, instruction::Instruction, ed25519_instruction, system_instruction, pubkey::Pubkey};
use anchor_client::{Client, Cluster};
use relayer_verifier::{accounts as rv_accounts, instruction as rv_ix, Voucher};
use std::rc::Rc;

#[test]
fn test_redeem_and_replay() -> anyhow::Result<()> {
    // Setup local validator via `anchor test` or `solana-test-validator` running
    let payer = Keypair::new();
    let url = Cluster::Localnet; // assumes local validator
    let client = Client::new(url, Rc::new(payer));
    let program = client.program(relayer_verifier::id());

    // Airdrop
    program.rpc().request_airdrop(&program.payer(), 2_000_000_000)?;

    // Create wtoken mint with payer as mint authority
    let wmint = Keypair::new();
    let rent = program.rpc().get_minimum_balance_for_rent_exemption(spl_token::state::Mint::LEN)?;
    let create_mint_ix = system_instruction::create_account(
        &program.payer(),
        &wmint.pubkey(),
        rent,
        spl_token::state::Mint::LEN as u64,
        &spl_token::id(),
    );
    let init_mint_ix = spl_token::instruction::initialize_mint2(
        &spl_token::id(), &wmint.pubkey(), &program.payer(), None, 9,
    )?;
    let tx = Transaction::new_signed_with_payer(
        &[create_mint_ix, init_mint_ix],
        Some(&program.payer()),
        &[program.payer_keypair(), &wmint],
        program.rpc().get_latest_blockhash()?,
    );
    program.rpc().send_and_confirm_transaction(&tx)?;

    // Initialize program state and set mint authority to PDA
    let (state_pda, _bump) = Pubkey::find_program_address(&[b"state"], &relayer_verifier::id());
    let (auth_pda, _abump) = Pubkey::find_program_address(&[b"auth", state_pda.as_ref()], &relayer_verifier::id());
    let admin = program.payer();
    let relayer_kp = Keypair::new(); // ed25519 relayer keypair

    program.request()
        .accounts(rv_accounts::Initialize {
            state: state_pda,
            admin,
            wtoken_mint: wmint.pubkey(),
            mint_authority: auth_pda,
            payer: admin,
            system_program: anchor_client::solana_sdk::system_program::id(),
            token_program: spl_token::id(),
        })
        .args(rv_ix::Initialize { program_admin: admin, relayer_pubkey: relayer_kp.pubkey(), })
        .signer(program.payer_keypair())
        .send()?;

    // Create ATA for payer to receive wTokens
    let ata = spl_associated_token_account::get_associated_token_address(&admin, &wmint.pubkey());
    let ata_ix = spl_associated_token_account::instruction::create_associated_token_account(&admin, &admin, &wmint.pubkey(), &spl_token::id());
    let tx = Transaction::new_signed_with_payer(&[ata_ix], Some(&admin), &[program.payer_keypair()], program.rpc().get_latest_blockhash()?) ;
    program.rpc().send_and_confirm_transaction(&tx)?;

    // Build voucher
    let voucher = Voucher {
        mint: wmint.pubkey(),
        amount: 1_000,
        from: admin,
        to: ata,
        nonce: 1,
        expiry_unix: (program.rpc().get_block_time(program.rpc().get_slot()?)? + 300) as i64,
        swap_commitment: [0u8;32],
        relayer_pubkey: relayer_kp.pubkey(),
    };
    let voucher_bytes = anchor_lang::AnchorSerialize::try_to_vec(&voucher)?;
    let sig = relayer_kp.sign_message(&voucher_bytes);

    // Prepend ed25519 verify instruction to the transaction
    let ed_ix: Instruction = ed25519_instruction::new_ed25519_instruction(&relayer_kp, &voucher_bytes);

    // Redeem once (should succeed)
    let (usage_pda, _ubump) = Pubkey::find_program_address(&[b"voucher", wmint.pubkey().as_ref(), &voucher.nonce.to_le_bytes()], &relayer_verifier::id());
    let req = program.request()
        .instruction(ed_ix.clone())
        .accounts(rv_accounts::RedeemVoucher {
            state: state_pda,
            voucher_usage: usage_pda,
            mint_authority: auth_pda,
            wtoken_mint: wmint.pubkey(),
            mint_to_account: ata,
            payer: admin,
            instruction_sysvar: anchor_client::solana_sdk::sysvar::instructions::id(),
            system_program: anchor_client::solana_sdk::system_program::id(),
            token_program: spl_token::id(),
        })
        .args(rv_ix::RedeemVoucher { voucher: voucher.clone(), signature: sig.to_bytes() })
        .signer(program.payer_keypair());
    req.send()?;

    // Redeem again (replay) should fail
    let err = program.request()
        .instruction(ed_ix)
        .accounts(rv_accounts::RedeemVoucher {
            state: state_pda,
            voucher_usage: usage_pda,
            mint_authority: auth_pda,
            wtoken_mint: wmint.pubkey(),
            mint_to_account: ata,
            payer: admin,
            instruction_sysvar: anchor_client::solana_sdk::sysvar::instructions::id(),
            system_program: anchor_client::solana_sdk::system_program::id(),
            token_program: spl_token::id(),
        })
        .args(rv_ix::RedeemVoucher { voucher: voucher.clone(), signature: sig.to_bytes() })
        .signer(program.payer_keypair())
        .send();
    assert!(err.is_err());

    // Expired voucher
    let mut expired = voucher.clone(); expired.expiry_unix -= 1000;
    let expired_bytes = anchor_lang::AnchorSerialize::try_to_vec(&expired)?;
    let sig2 = relayer_kp.sign_message(&expired_bytes);
    let ed2: Instruction = ed25519_instruction::new_ed25519_instruction(&relayer_kp, &expired_bytes);
    let (usage2, _b2) = Pubkey::find_program_address(&[b"voucher", wmint.pubkey().as_ref(), &expired.nonce.to_le_bytes()], &relayer_verifier::id());
    let res = program.request()
        .instruction(ed2)
        .accounts(rv_accounts::RedeemVoucher{
            state: state_pda, voucher_usage: usage2, mint_authority: auth_pda, wtoken_mint: wmint.pubkey(), mint_to_account: ata, payer: admin,
            instruction_sysvar: anchor_client::solana_sdk::sysvar::instructions::id(), system_program: anchor_client::solana_sdk::system_program::id(), token_program: spl_token::id(),
        })
        .args(rv_ix::RedeemVoucher { voucher: expired, signature: sig2.to_bytes() })
        .signer(program.payer_keypair())
        .send();
    assert!(res.is_err());

    // Tamper: change amount but keep original signature
    let mut tampered = voucher.clone(); tampered.amount = 2_000; // signature no longer matches
    let ed3: Instruction = ed25519_instruction::new_ed25519_instruction(&relayer_kp, &voucher_bytes); // still signed over original
    let (usage3, _b3) = Pubkey::find_program_address(&[b"voucher", wmint.pubkey().as_ref(), &tampered.nonce.to_le_bytes()], &relayer_verifier::id());
    let res2 = program.request()
        .instruction(ed3)
        .accounts(rv_accounts::RedeemVoucher{ state: state_pda, voucher_usage: usage3, mint_authority: auth_pda, wtoken_mint: wmint.pubkey(), mint_to_account: ata, payer: admin,
            instruction_sysvar: anchor_client::solana_sdk::sysvar::instructions::id(), system_program: anchor_client::solana_sdk::system_program::id(), token_program: spl_token::id(), })
        .args(rv_ix::RedeemVoucher { voucher: tampered, signature: sig.to_bytes() })
        .signer(program.payer_keypair())
        .send();
    assert!(res2.is_err());

    Ok(())
}
