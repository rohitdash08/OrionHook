import express from "express";
import { Connection, PublicKey, TransactionInstruction, TransactionMessage, VersionedTransaction, Keypair } from "@solana/web3.js";
import { z } from "zod";
import bs58 from "bs58";
import { simulateTransferWithHook } from "./simulate.js";
import { signVoucher } from "./voucher.js";
import { Voucher } from "./types.js";
import fs from "fs";

const app = express();
app.use(express.json());

const RPC_URL = process.env.RPC_URL || "http://127.0.0.1:8899";
let RELAYER_PUBKEY = process.env.RELAYER_PUBKEY || ""; // base58
const RELAYER_SECRET = process.env.RELAYER_SECRET || ""; // base58 secret key
const RELAYER_KEYPAIR_PATH = process.env.RELAYER_KEYPAIR_PATH || ""; // path to keypair json

let relayerSecretBytes: Uint8Array | null = null;
if (RELAYER_SECRET) {
  relayerSecretBytes = bs58.decode(RELAYER_SECRET);
}
if (!relayerSecretBytes && RELAYER_KEYPAIR_PATH) {
  const raw = JSON.parse(fs.readFileSync(RELAYER_KEYPAIR_PATH, "utf8")) as number[];
  const sec = Uint8Array.from(raw);
  const kp = Keypair.fromSecretKey(sec);
  relayerSecretBytes = kp.secretKey;
  if (!RELAYER_PUBKEY) {
    RELAYER_PUBKEY = kp.publicKey.toBase58();
  }
}

const connection = new Connection(RPC_URL, { commitment: "confirmed" });

const approvalReq = z.object({
  voucher: z.object({
    mint: z.string(),
    amount: z.string(),
    from: z.string(),
    to: z.string(),
    nonce: z.string(),
    expiry_unix: z.string(),
    swap_commitment: z.string(),
    relayer_pubkey: z.string(),
  }),
  simulatedIxs: z.array(z.string()), // base64-encoded instructions for simulation
  payer: z.string(),
});

app.get("/health", async (_req, res) => {
  try {
    const slot = await connection.getSlot();
    return res.json({ ok: true, relayer_pubkey: RELAYER_PUBKEY, slot });
  } catch (e) {
    return res.status(500).json({ ok: false, error: String(e) });
  }
});

app.post("/approve", async (req, res) => {
  try {
    if (!relayerSecretBytes) throw new Error("Relayer secret not configured. Set RELAYER_SECRET or RELAYER_KEYPAIR_PATH.");
    const p = approvalReq.parse(req.body);
    const payer = new PublicKey(p.payer);
    const ixs = p.simulatedIxs.map((b64) => TransactionInstruction.deserialize(Buffer.from(b64, "base64")));
    const commitment = await simulateTransferWithHook(connection, ixs, payer);

    // attach commitment into voucher
    const v: Voucher = { ...p.voucher, swap_commitment: Buffer.from(commitment).toString("hex") };
    const sig = signVoucher(v, relayerSecretBytes);
    return res.json({ voucher: v, signature: sig, relayer: RELAYER_PUBKEY });
  } catch (e) {
    console.error(e);
    return res.status(400).json({ error: String(e) });
  }
});

const port = Number(process.env.PORT || 8787);
app.listen(port, () => console.log(`Relayer listening on ${port}`));
