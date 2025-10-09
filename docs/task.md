# Solana Betting Platform - High-Level Architecture

This document outlines the architecture, components, and flow for a decentralized betting platform on the Solana blockchain. The platform allows users to create markets, place bets using USDC, and claim rewards in a secure, trustless way.

---

## 1. High-Level Flow

```mermaid
flowchart TD
    A[User connects wallet] --> B[Frontend UI]
    B --> C[Sign transactions via wallet]
    C --> D[Send transactions to Solana blockchain]
    D --> E[Smart Contract executes logic]
    E --> F[PDAs updated (Market, Vault, UserBet)]
    F --> B[Frontend fetches updated state]
````

**Flow Description:**

1. Users connect their wallets (Phantom, Solflare, Backpack) via the frontend.
2. Users interact with the UI to create markets, place bets, settle markets, or claim rewards.
3. All critical actions require users to **sign transactions** using their wallets.
4. Transactions are sent to the Solana blockchain, where the **smart contract executes the logic**.
5. Program Derived Addresses (PDAs) are updated to reflect the current state.
6. Frontend fetches on-chain data to update UI in real-time.

---

## 2. Frontend

**Purpose:** Provide a seamless user interface for interacting with the smart contract.

**Responsibilities:**

* Wallet connection and authentication
* Market creation forms
* Bet placement forms
* Claiming rewards
* Displaying market data, bet history, and results

**Technologies:**

* React / Next.js
* `@solana/web3.js` or `@project-serum/anchor`
* `@solana/wallet-adapter-react` (Phantom, Solflare, Backpack)

**Interaction with Smart Contracts:**

* Frontend builds transactions calling smart contract instructions (`createMarket`, `placeBet`, etc.)
* Users **sign transactions** in their wallets.
* Frontend listens for confirmations and updates UI accordingly.

---

## 3. Backend (Optional)

**Purpose:** Indexing, caching, and additional business logic. Optional because most state is on-chain.

**Responsibilities:**

* Index all markets, bets, and outcomes for faster querying
* Verify signatures (if doing custom wallet auth)
* Aggregate analytics for frontend dashboards
* Serve cached data to reduce RPC load

**Technologies:**

* Node.js / Express or FastAPI
* Solana Web3.js / Helius API
* Database (PostgreSQL or MongoDB) for caching

**Interaction with Frontend:**

* Frontend queries backend for market lists, user bets, and past outcomes
* Backend reads on-chain PDAs or cached indexes

---

## 4. Smart Contracts (Solana Program)

**Purpose:** Core logic of the betting platform. All fund handling and bet settlements are on-chain.

**Technologies:**

* Rust + Anchor framework
* Deployed as a Solana program

**Program Structure:**

* **PDAs (Program Derived Addresses)**

  | PDA     | Purpose                      | Derived From                          | Data Stored                                                         |
  | ------- | ---------------------------- | ------------------------------------- | ------------------------------------------------------------------- |
  | Market  | Represents a betting market  | ["market", market_id]                 | question, options, deadline, creator, vault, status, winning_option |
  | Vault   | Holds locked USDC/SOL        | ["vault", market_pda]                 | token account, total pool                                           |
  | UserBet | Tracks individual user bets  | ["user_bet", user_pubkey, market_pda] | user, option, amount, claimed                                       |
  | Config  | Stores global settings/admin | ["config"]                            | admin_pubkey, fee_rate                                              |

* **Instructions / Methods**

  1. `initialize_config(admin_pubkey, fee_rate)`

     * Set global admin and fee structure
  2. `create_market(question, options, deadline)`

     * Create a new market PDA + vault PDA
  3. `place_bet(option_index, amount)`

     * Lock funds in vault and record user bet
  4. `close_market()`

     * Mark market as closed after deadline
  5. `settle_market(correct_option)`

     * Admin marks winning option, updates market status
  6. `claim_rewards()`

     * Users claim their winnings from vault
  7. `collect_fees()` (optional)

     * Admin withdraws platform fees

**Interaction with Frontend:**

* Frontend builds and sends transactions for each instruction
* Users sign transactions in their wallets
* Smart contract updates PDAs accordingly
* Frontend fetches PDAs to reflect the latest state

---

## 5. Summary

**Key Points:**

* The app is **frontend-heavy** because wallet interactions and UI are crucial.
* **Smart contract in Rust** handles all critical logic, ensuring fairness and transparency.
* Backend is optional but recommended for caching and analytics.
* Users interact mostly via their wallets, so no need to store private keys on your servers.
* All funds (USDC/SOL) are handled on-chain using vault PDAs.

---

Next Steps:

1. Define **exact data structures** for Market, Vault, and UserBet PDAs.
2. Draft **Anchor program methods** with input/output types.
3. Create **frontend skeleton** with wallet connection and transaction signing.
4. (Optional) Set up backend for indexing and caching.
