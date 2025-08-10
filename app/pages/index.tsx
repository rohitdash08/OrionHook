import dynamic from "next/dynamic";
const WalletMultiButton = dynamic(() => import("@solana/wallet-adapter-react-ui").then(m => m.WalletMultiButton), { ssr: false });

export default function Home(){
  return (
    <main style={{padding:20}}>
      <h1>Token-2022 Hook AMM Demo</h1>
      <WalletMultiButton />
      <ul>
        <li><a href="/create-mint">Create Token-2022 Mint (with Hook)</a></li>
        <li><a href="/create-pool">Create Pool (wToken/SOL)</a></li>
        <li><a href="/swap">Swap</a></li>
        <li><a href="/liquidity">Add/Remove Liquidity</a></li>
        <li><a href="/admin">Hook Admin</a></li>
      </ul>
    </main>
  );
}
