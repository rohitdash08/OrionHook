import { Connection, PublicKey, TransactionMessage, VersionedTransaction, TransactionInstruction } from "@solana/web3.js";

export async function simulateTransferWithHook(
  connection: Connection,
  ixs: TransactionInstruction[],
  payer: PublicKey,
): Promise<Uint8Array> {
  const { blockhash } = await connection.getLatestBlockhash();
  const msg = new TransactionMessage({ payerKey: payer, recentBlockhash: blockhash, instructions: ixs }).compileToV0Message();
  const tx = new VersionedTransaction(msg);
  const res = await connection.simulateTransaction(tx, { sigVerify: false, commitment: "processed" });
  if (res.value.err) {
    throw new Error("HookSimulationFailed: " + JSON.stringify(res.value.err));
  }
  const logs = (res.value.logs || []).join("\n");
  const enc = new TextEncoder();
  const data = enc.encode(blockhash + "|" + logs);
  const digest = await crypto.subtle.digest("SHA-256", data);
  return new Uint8Array(digest);
}
