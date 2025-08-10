import { Connection, PublicKey, TransactionInstruction } from "@solana/web3.js";
import bs58 from "bs58";
import { ApprovalResponse, AdapterConfig } from "./types.js";

export function serializeVoucher(v: ApprovalResponse["voucher"]): Uint8Array {
  const toLe64 = (n: string) => { const b = Buffer.alloc(8); b.writeBigUInt64LE(BigInt(n)); return b; };
  return Buffer.concat([
    bs58.decode(v.mint),
    toLe64(v.amount),
    bs58.decode(v.from),
    bs58.decode(v.to),
    toLe64(v.nonce),
    Buffer.from(new BigUint64Array([BigInt(v.expiry_unix)]).buffer), // i64 little-endian
    Buffer.from(v.swap_commitment, "hex"),
    bs58.decode(v.relayer_pubkey)
  ]);
}

export function ed25519VerifyIx(msg: Uint8Array, sig: Uint8Array, pubkey: Uint8Array): TransactionInstruction {
  // Placeholder minimal IX (for demo). Replace with Ed25519Program.createInstructionWithPublicKey for production
  return new TransactionInstruction({ keys: [], programId: new PublicKey("Ed25519SigVerify111111111111111111111111111"), data: Buffer.alloc(0) });
}

export async function buildVerifyAndMintIxs(
  connection: Connection,
  cfg: AdapterConfig,
  approval: ApprovalResponse,
  recipient: PublicKey
): Promise<TransactionInstruction[]> {
  const v = approval.voucher;
  const message = serializeVoucher(v);
  const edIx = ed25519VerifyIx(message, bs58.decode(approval.signature), bs58.decode(approval.relayer));
  // TODO: Build actual Anchor-encoded instruction for relayer_verifier::redeem_voucher
  const verifyIx = new TransactionInstruction({ programId: cfg.rvpProgramId, keys: [], data: Buffer.from([0]) });
  return [edIx, verifyIx];
}
