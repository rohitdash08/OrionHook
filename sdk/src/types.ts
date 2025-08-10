import { PublicKey } from "@solana/web3.js";

export type ApprovalResponse = {
  voucher: {
    mint: string;          // canonical mint
    amount: string;        // u64
    from: string;          // pubkey
    to: string;            // pubkey
    nonce: string;         // u64
    expiry_unix: string;   // i64
    swap_commitment: string; // hex
    relayer_pubkey: string;  // pubkey of relayer
  };
  signature: string; // base58
  relayer: string;   // base58 relayer pubkey
};

export type AdapterConfig = {
  relayerUrl: string;
  rvpProgramId: PublicKey;
};
