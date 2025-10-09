# Solana Betting Platform - Full Bet Lifecycle

This document describes the **full lifecycle of a bet** on the Solana betting platform, from market creation to claiming rewards. It details **frontend interactions, smart contract instructions, and on-chain account updates**.

---

## 1. Market Creation

**Goal:** Enable a user (creator) to create a new betting market.

**Frontend Actions:**
1. User opens “Create Market” form.
2. User inputs:
    - Question/prediction (string)
    - Options (e.g., YES/NO)
    - Deadline (timestamp)
3. Frontend builds `createMarket` transaction using Anchor:
    ```ts
    program.methods.createMarket(question, options, deadline)
         .accounts({ creator, marketPda, vaultPda, systemProgram, tokenProgram })
    ```
4. User signs transaction in wallet (Phantom/Backpack).
5. Transaction is sent to Solana RPC and confirmed.

**Smart Contract Actions:**
1. Verify `creator` signature.
2. Derive **Market PDA** using `["market", market_count]`.
3. Derive **Vault PDA** using `["vault", market_pda]`.
4. Initialize:
    * Market PDA:
      * question, options, deadline, creator, vault address, status = "open"
    * Vault PDA:
      * Associated USDC token account, total_pool = 0
5. Emit event `MarketCreated`.

**On-Chain State Updates:**
* New Market PDA account created
* Vault PDA account created (empty)
* No funds yet locked

---

## 2. Placing a Bet

**Goal:** Allow users to place a bet on a specific option with USDC or SOL.

**Frontend Actions:**
1. User selects market and option to bet on.
2. User enters amount (USDC).
3. Frontend fetches:
    * User token account (for USDC)
    * Market vault token account
4. Frontend builds `placeBet` transaction:
    ```ts
    program.methods.placeBet(optionIndex, amount)
         .accounts({ user, userBetPda, marketPda, vaultPda, userTokenAccount, vaultTokenAccount, tokenProgram })
    ```
5. User signs transaction in wallet.
6. Frontend shows pending status; updates UI on confirmation.

**Smart Contract Actions:**
1. Verify market is **open** and deadline not passed.
2. Derive **UserBet PDA** using `["user_bet", user_pubkey, market_pda]`.
3. Transfer `amount` from `user_token_account` → `vault_token_account`.
4. Record in UserBet PDA:
    * user_pubkey, option_index, amount, claimed = false
5. Update Market Vault PDA:
    * total_pool += amount
    * total_pool_per_option[option_index] += amount
6. Emit event `BetPlaced`.

**On-Chain State Updates:**
* UserBet PDA created/updated
* Vault PDA updated with new total pool
* USDC transferred from user → vault

* UserBet PDA created/updated
* Vault PDA updated with new total pool
* USDC transferred from user → vault

---

## 3. Closing the Market

**Goal:** Prevent further bets after the deadline.

**Frontend Actions:**

1. Admin or market creator clicks “Close Market”.
2. Frontend builds `closeMarket` transaction.
3. Transaction is signed by admin/creator wallet.
4. UI shows market is closed.

**Smart Contract Actions:**

1. Verify caller is authorized (creator or admin).
2. Verify current timestamp >= deadline.
3. Update Market PDA:

   * status = "closed"
4. Emit event `MarketClosed`.

**On-Chain State Updates:**

* Market PDA status updated to "closed"
* No further bets allowed

---

## 4. Settling the Market

**Goal:** Mark the winning option and prepare funds for distribution.

**Frontend Actions:**

1. Admin/trusted authority selects winning option.
2. Frontend builds `settleMarket(correctOption)` transaction.
3. Admin signs transaction.
4. UI updates market status to "settled".

**Smart Contract Actions:**

1. Verify caller is admin/trusted authority.
2. Verify market.status == "closed".
3. Update Market PDA:

   * winning_option = correctOption
   * status = "settled"
4. Emit event `MarketSettled`.

**On-Chain State Updates:**

* Market PDA updated with winning option
* Market status changed to "settled"

---

## 5. Claiming Rewards

**Goal:** Allow users who placed winning bets to claim their payout.

**Frontend Actions:**

1. User opens resolved market.
2. Frontend shows “Claim Rewards” button if:

   * Market is settled
   * User bet on winning option
   * UserBet.claimed == false
3. User clicks claim → frontend builds `claimRewards` transaction:

   ```ts
   program.methods.claimRewards()
       .accounts({ user, userBetPda, marketPda, vaultPda, vaultTokenAccount, userTokenAccount, tokenProgram })
   ```
4. User signs transaction.
5. UI updates with new balance.

**Smart Contract Actions:**

1. Verify UserBet exists and claimed == false.
2. Verify Market PDA.status == "settled".
3. Verify UserBet.option_index == Market.winning_option.
4. Calculate payout:

   ```
   payout = (userBet.amount / total_correct_pool) * vault_total_balance
   ```
5. Transfer payout from vault_token_account → user_token_account.
6. Mark UserBet.claimed = true.
7. Emit event `RewardClaimed`.

**On-Chain State Updates:**

* Vault PDA token balance decreases
* User token account increases by payout
* UserBet.claimed = true

---

## 6. Optional: Admin Fee Collection

**Goal:** Allow admin to collect platform fees from market vaults.

**Frontend Actions:**

1. Admin clicks “Collect Fees”.
2. Build `collectFees` transaction.
3. Admin signs.

**Smart Contract Actions:**

1. Verify caller = admin.
2. Transfer accumulated fees from vault → admin token account.

**On-Chain State Updates:**

* Vault balance decreases
* Admin token account increases

---

## 7. Summary Table

| Step          | Frontend                         | Smart Contract                                           | On-Chain State                                         |
| ------------- | -------------------------------- | -------------------------------------------------------- | ------------------------------------------------------ |
| Create Market | Fill form → sign txn             | Create Market & Vault PDA                                | Market PDA, Vault PDA                                  |
| Place Bet     | Select option → sign txn         | Create/Update UserBet PDA, transfer USDC                 | UserBet PDA, Vault PDA balance                         |
| Close Market  | Click Close → sign txn           | Update Market PDA.status = closed                        | Market PDA                                             |
| Settle Market | Select winning option → sign txn | Update Market PDA.status = settled, store winning_option | Market PDA                                             |
| Claim Rewards | Click Claim → sign txn           | Transfer payout, mark UserBet.claimed = true             | UserBet.claimed, Vault PDA balance, User token account |
| Collect Fees  | Click Collect → sign txn         | Transfer fees to admin                                   | Vault PDA, Admin token account                         |

---

### 🔐 Key Points

* All **funds are on-chain** in Vault PDAs; frontend only triggers signed transactions.
* Users **never expose private keys**; all signing happens via wallet.
* Smart contract enforces:

  * Market deadlines
  * Correct payouts
  * One-time claims
  * Administrative controls
* Events emitted at each step allow frontend or backend to **update UI in real-time**.

---

This document covers **all steps from market creation → bet placement → settlement → claiming rewards** with no fluff.