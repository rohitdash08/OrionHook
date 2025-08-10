import nacl from "tweetnacl";
import bs58 from "bs58";
import { Voucher } from "./types.js";

function u64le(n: string) { const b = Buffer.alloc(8); b.writeBigUInt64LE(BigInt(n)); return b; }
function i64le(n: string) { const b = Buffer.alloc(8); b.writeBigInt64LE(BigInt(n)); return b; }

export function encodeVoucher(v: Voucher): Uint8Array {
  return Buffer.concat([
    bs58.decode(v.mint),
    u64le(v.amount),
    bs58.decode(v.from),
    bs58.decode(v.to),
    u64le(v.nonce),
    i64le(v.expiry_unix),
    Buffer.from(v.swap_commitment, "hex"),
    bs58.decode(v.relayer_pubkey),
  ]);
}

export function signVoucher(v: Voucher, secretKey: Uint8Array) {
  const msg = encodeVoucher(v);
  const sig = nacl.sign.detached(msg, secretKey);
  return bs58.encode(sig);
}
