import { useConnection, useWallet } from "@solana/wallet-adapter-react";
import { useState } from "react";

export default function CreatePool(){
  const { publicKey } = useWallet();
  const [status, setStatus] = useState<string>("");
  return (
    <main style={{padding:20}}>
      <h2>Create Pool (wToken/SOL)</h2>
      <p>In this demo, pool creation is handled via adapter/scripts. We expose this page for future integration with a chosen AMM SDK.</p>
      <p>Wallet: {publicKey?.toBase58() ?? "not connected"}</p>
      <p>{status}</p>
    </main>
  );
}
