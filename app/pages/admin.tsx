import { useConnection, useWallet } from "@solana/wallet-adapter-react";
import { useCallback, useState } from "react";

export default function Admin(){
  const { connection } = useConnection();
  const { publicKey } = useWallet();
  const [status, setStatus] = useState<string>("");

  const onInit = useCallback(async () => {
    setStatus("Admin flows (init state, set relayer) are scripted via Anchor for now. UI placeholder ready.");
  },[]);

  return (
    <main style={{padding:20}}>
      <h2>Admin (Hook Registry / Program Config)</h2>
      <button onClick={onInit}>Initialize / Set Relayer (placeholder)</button>
      <p>Wallet: {publicKey?.toBase58() ?? "not connected"}</p>
      <p>{status}</p>
    </main>
  );
}
