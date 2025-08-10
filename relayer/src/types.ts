export type Voucher = {
  mint: string;              // canonical Token-2022 mint (base58)
  amount: string;            // u64 as string
  from: string;              // base58
  to: string;                // base58 (recipient ATA or token account)
  nonce: string;             // u64
  expiry_unix: string;       // i64, seconds
  swap_commitment: string;   // hex 32 bytes
  relayer_pubkey: string;    // base58
};
