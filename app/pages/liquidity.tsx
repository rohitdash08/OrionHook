import { useWallet } from "@solana/wallet-adapter-react";

export default function Liquidity(){
  const { publicKey } = useWallet();
  return (
    <main style={{padding:20}}>
      <h2>Add / Remove Liquidity</h2>
      <p>Adapter hooks for chosen AMM will be wired here. For now, use the E2E script to drive liquidity ops.</p>
      <p>Wallet: {publicKey?.toBase58() ?? "not connected"}</p>
    </main>
  );
}
