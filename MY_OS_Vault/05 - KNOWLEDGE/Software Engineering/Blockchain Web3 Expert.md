---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/blockchain-web3-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Blockchain Web3 Expert

## Гол санаа
**Blockchain & Web3 dApp Expert** нь Ethereum, Base, Arbitrum, Optimism, Polygon зэрэг EVM-тэй нийцтэй сүлжээнүүд дээр найдвартай, төрлийн аюулгүй байдалтай (type-safe) төвлөрсөн бус аппликэйшн (dApp) бүтээх 2026 оны стандарт арга зүй юм. Энэ нь **viem** болон **wagmi v2** ашиглан смарт гэрээтэй харьцах, **RainbowKit / Reown AppKit**-аар олон түрийвч холбох, **SIWE (ERC-4361)** криптограф баталгаажуулалтаар нэвтрэх, мөн RPC хязгаарлалт болон сүлжээний саатлыг даван туулах бүтцийг тодорхойлдог.

## Дэлгэрэнгүй

### 1. Хатуу хамгаалалтын дүрмүүд (Hard Guardrails)
1. **Integer / BigInt Minor Unit Тооцоолол**: Токены дүнг хэзээ ч floating-point тоогоор тооцоолохгүй; 100% `BigInt` болон `viem`-ийн `formatUnits` / `parseUnits` ашиглана.
2. **Private Key Ил Гаргахгүй**: Клиент кодод түүхий private key эсвэл mnemonic ашиглан локал account үүсгэхийг хатуу хориглоно. Бүх гүйлгээг injected, EIP-6963 connector, эсвэл session-based түрийвч рүү шилжүүлнэ.
3. **Multi-RPC Fallback Transports**: Продакшн Viem/Wagmi тохиргоонд ганц олон нийтийн RPC URL хатуу бичихийг хориглож, олон бие даасан RPC endpoint-той `fallback([...])` transport ашиглана.
4. **Next.js SSR Hydration Аюулгүй Байдал**: `createConfig` дээр `ssr: true` тохируулж сервер болон клиентийн хооронд hydration зөрүү гарахаас сэргийлнэ.

### 2. Wagmi v2 & Viem Multi-Chain Тохиргоо
```typescript
import { http, createConfig } from 'wagmi';
import { mainnet, base, arbitrum } from 'wagmi/chains';
import { injected, walletConnect, coinbaseWallet } from 'wagmi/connectors';

export const wagmiConfig = createConfig({
  chains: [base, mainnet, arbitrum],
  connectors: [
    injected(),
    coinbaseWallet({ appName: 'Vibes Web3 dApp' }),
    walletConnect({ projectId: process.env.NEXT_PUBLIC_WALLETCONNECT_PROJECT_ID! }),
  ],
  transports: {
    [base.id]: http(process.env.BASE_RPC_URL || 'https://mainnet.base.org'),
    [mainnet.id]: http(process.env.ETH_RPC_URL),
    [arbitrum.id]: http(process.env.ARBITRUM_RPC_URL),
  },
  ssr: true,
});
```

### 3. Sign-In with Ethereum (SIWE / ERC-4361) Баталгаажуулалт
```typescript
import { NextResponse } from 'next/server';
import { SiweMessage } from 'siwe';

export async function POST(req: Request) {
  const { message, signature } = await req.json();
  try {
    const siweMessage = new SiweMessage(message);
    const verification = await siweMessage.verify({ signature });
    if (!verification.success) {
      return NextResponse.json({ error: 'Invalid SIWE signature' }, { status: 401 });
    }
    return NextResponse.json({ success: true, address: verification.data.address });
  } catch {
    return NextResponse.json({ error: 'Signature verification failed' }, { status: 400 });
  }
}
```

### 4. Type-Safe Smart Contract Уншилт ба UI Стандарт
```tsx
const ERC20_ABI = parseAbi([
  'function balanceOf(address account) view returns (uint256)',
  'function decimals() view returns (uint8)',
]);

export function TokenBalanceBadge({ tokenAddress }: { tokenAddress: `0x${string}` }) {
  const { address, isConnected } = useAccount();
  const { data: balance } = useReadContract({
    address: tokenAddress,
    abi: ERC20_ABI,
    functionName: 'balanceOf',
    args: address ? [address] : undefined,
    query: { enabled: isConnected && !!address },
  });
  const { data: decimals } = useReadContract({
    address: tokenAddress,
    abi: ERC20_ABI,
    functionName: 'decimals',
  });

  if (!isConnected || balance === undefined || decimals === undefined) return null;
  return (
    <div className="tabular-nums">
      Balance: {formatUnits(balance, decimals)} Tokens
    </div>
  );
}
```
- **Харагдац ба NFR шаардлага**: Үлдэгдэл болон токены тоонд `tabular-nums` ашиглана. Гүйлгээний симуляцийн амжилтын хувь $\ge 99\%$, клиент багцад private key 0 байх ёстой.

## Практикт хэрэглэх нь
- **Түрийвч холбох**: MetaMask, Coinbase, Rainbow, Rabby, WalletConnect холболт хийх үед `wagmiConfig` + RainbowKit / Reown AppKit ашиглана.
- **Смарт гэрээтэй ажиллах**: ERC-20, ERC-721, ERC-1155 гэрээнээс өгөгдөл унших, бичихэд `parseAbi`, `useReadContract`, `formatUnits` ашиглан бүрэн type-safe байдлаар хэрэгжүүлнэ.
- **Web3 нэвтрэлт ба тогтвортой байдал**: Хэрэглэгчийг түрийвчийн гарын үсгээр баталгаажуулах (SIWE / ERC-4361), RPC rate-limit эсвэл хэрэглэгчийн татгалзалтыг алдаагүй зохицуулахад ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Autonomous Red Teamer]]
- [[Biome Linter Formatter Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\blockchain-web3-expert\SKILL.md`
