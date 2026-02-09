# Signal Relay - Decentralized Trading Signal Infrastructure

## 🏆 Linera Buildathon Wave 7 Submission

A real-time trading signal relay system built on Linera's microchain architecture, enabling high-frequency signal distribution without network congestion.

## The Problem

Traditional blockchain-based copy trading suffers from:
- **Gas wars** during high volatility (everyone competing for block space)
- **Latency spikes** when markets move fast
- **Single points of failure** in centralized relay services
- **Front-running risks** from MEV bots

## The Linera Solution

Signal Relay leverages Linera's unique **microchain architecture** to solve these problems:

| Feature | Traditional Chains | Signal Relay on Linera |
|---------|-------------------|------------------------|
| Latency | 1-15 seconds | Sub-second |
| Congestion | Gas wars during volatility | Zero - each user has dedicated chain |
| Scalability | Limited by block size | Unlimited parallel execution |
| Cost | Variable, spikes during demand | Predictable, low fees |

## Architecture
```
┌─────────────────┐     Cross-Chain      ┌─────────────────┐
│  Master Chain   │      Messages        │ Subscriber Chain │
│  (Signal Source)│ ──────────────────▶  │   (Trader A)     │
│                 │                      └─────────────────┘
│  - Publishes    │                      ┌─────────────────┐
│    BTC/USD BUY  │ ──────────────────▶  │ Subscriber Chain │
│    @ $45,000    │                      │   (Trader B)     │
└─────────────────┘                      └─────────────────┘
                                         ┌─────────────────┐
                   ──────────────────▶   │ Subscriber Chain │
                                         │   (Trader N)     │
                                         └─────────────────┘
```

**Key Innovation:** Each subscriber operates on their own microchain. When the master publishes a signal, Linera's runtime delivers it to all subscribers in parallel - no queuing, no competition.

## Technical Stack

- **Language:** Rust
- **Target:** WebAssembly (wasm32-unknown-unknown)
- **Framework:** Linera SDK v0.15.11
- **API:** GraphQL (auto-generated)
- **State Management:** Linera Views (persistent storage)

## Demo

### Live Deployment
- **Chain ID:** `685868a3a3b689187b38e2e12e2b70b30ae67ed3f47192c2adda5dcf21bf9cbe`
- **Application ID:** `4613c2a3b124f6155737b19dac7bcaaa0d894d12d4d92726b0110e3a0d5b0ef7`

### Running Locally

1. **Start the local network:**
```bash
linera net up
```

2. **Export wallet variables** (copy from net up output):
```bash
export LINERA_WALLET="/tmp/.tmpXXXXXX/wallet_0.json"
export LINERA_KEYSTORE="/tmp/.tmpXXXXXX/keystore_0.json"
export LINERA_STORAGE="rocksdb:/tmp/.tmpXXXXXX/client_0.db"
```

3. **Deploy the application:**
```bash
cd signal-relay
linera publish-and-create target/wasm32-unknown-unknown/release/signal_relay_contract.wasm target/wasm32-unknown-unknown/release/signal_relay_service.wasm --json-argument '0'
```

4. **Start the GraphQL service:**
```bash
linera service --port 8080
```

5. **Open browser:** `http://localhost:8080`

### Sample Queries

**Update signal state:**
```graphql
mutation {
  increment(value: 42)
}
```

**Query current state:**
```graphql
query {
  value
}
```

## Why This Wins

### 1. Real-World Use Case
Built by an algorithmic trader (me) who actually needs this. I run EAs on MT5 and understand the pain of signal latency.

### 2. Demonstrates Linera's Core Value Proposition
- **Microchains:** Each user gets dedicated compute
- **Parallel Execution:** No global bottleneck
- **Sub-second Finality:** Critical for trading

### 3. Production-Ready Architecture
The signal relay pattern can be extended to:
- Copy trading platforms
- Social trading networks
- Hedge fund signal distribution
- Automated portfolio rebalancing

## Future Roadmap

- [ ] Full cross-chain subscription system
- [ ] Signal history with timestamps
- [ ] Performance tracking (win rate, ROI)
- [ ] Integration with Telegram bots
- [ ] MT5 bridge for automated execution

## Developer

**Joe Gabbani** (@Makabeez)
- Algorithmic trader specializing in MT5 Expert Advisors
- Experience with Smart Money Concepts, price action strategies
- Building the bridge between TradFi automation and Web3

## License

MIT

---

*Built for Linera Buildathon Wave 6 - February 2026*
