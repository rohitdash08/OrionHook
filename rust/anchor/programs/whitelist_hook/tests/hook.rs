use anchor_client::{Client, Cluster};
use anchor_client::solana_sdk::{signature::{Keypair, Signer}, pubkey::Pubkey};
use whitelist_hook::{accounts as wh_accounts, instruction as wh_ix};
use std::rc::Rc;

#[test]
fn test_whitelist_accept_reject() -> anyhow::Result<()> {
    let payer = Keypair::new();
    let client = Client::new(Cluster::Localnet, Rc::new(payer));
    let program = client.program(whitelist_hook::id());
    program.rpc().request_airdrop(&program.payer(), 2_000_000_000)?;

    // Initialize registry
    let (registry, _) = Pubkey::find_program_address(&[b"registry"], &whitelist_hook::id());
    program.request()
        .accounts(wh_accounts::Initialize { registry, owner: program.payer(), system_program: anchor_client::solana_sdk::system_program::id() })
        .args(wh_ix::Initialize {})
        .signer(program.payer_keypair())
        .send()?;

    // Create entries for sender and recipient
    let sender = program.payer();
    let recipient = Keypair::new().pubkey();
    let (sender_entry, _) = Pubkey::find_program_address(&[b"entry", registry.as_ref(), sender.as_ref()], &whitelist_hook::id());
    let (recipient_entry, _) = Pubkey::find_program_address(&[b"entry", registry.as_ref(), recipient.as_ref()], &whitelist_hook::id());

    // Set both allowed=true
    program.request()
        .accounts(wh_accounts::SetEntry { registry, entry: sender_entry, owner: program.payer(), user: sender, system_program: anchor_client::solana_sdk::system_program::id() })
        .args(wh_ix::SetEntry { user: sender, allowed: true })
        .signer(program.payer_keypair())
        .send()?;
    program.request()
        .accounts(wh_accounts::SetEntry { registry, entry: recipient_entry, owner: program.payer(), user: recipient, system_program: anchor_client::solana_sdk::system_program::id() })
        .args(wh_ix::SetEntry { user: recipient, allowed: true })
        .signer(program.payer_keypair())
        .send()?;

    // pre_transfer should succeed
    program.request()
        .accounts(wh_accounts::PreTransfer { registry, sender: sender_entry, recipient: recipient_entry })
        .args(wh_ix::PreTransfer { _mint: Pubkey::new_from_array([0u8;32]), from: sender, to: recipient, _amount: 1000 })
        .send()?;

    // Toggle recipient to false -> should fail
    program.request()
        .accounts(wh_accounts::SetEntry { registry, entry: recipient_entry, owner: program.payer(), user: recipient, system_program: anchor_client::solana_sdk::system_program::id() })
        .args(wh_ix::SetEntry { user: recipient, allowed: false })
        .signer(program.payer_keypair())
        .send()?;

    let res = program.request()
        .accounts(wh_accounts::PreTransfer { registry, sender: sender_entry, recipient: recipient_entry })
        .args(wh_ix::PreTransfer { _mint: Pubkey::new_from_array([0u8;32]), from: sender, to: recipient, _amount: 1000 })
        .send();
    assert!(res.is_err());

    Ok(())
}
