you can think of it as having a **master “config/admin” account** that manages permissions and optionally platform-level settings, but **it doesn’t hold users’ funds**. All other accounts (markets, vaults, user bets) are **PDAs derived from the program**. Let me break it down and then I’ll give you a visual diagram.

---

## 🧱 On-Chain Account Structure

### 1. **Config / Master Account**

* **Purpose:** Holds global configuration and admin authority.
* **PDA:** `["config"]`
* **Data Stored:**

  * Admin public key
  * Fee rate (optional)
* **Controls:**

  * Only admin can settle markets
  * Only admin can collect fees
* **Funds:** None

---

### 2. **Market Account**

* **Purpose:** Stores a single betting market.
* **PDA:** `["market", market_id]`
* **Data Stored:**

  * Question/prediction
  * Options
  * Creator
  * Deadline
  * Vault address
  * Status (open/closed/settled)
  * Winning option (after settlement)
* **Funds:** None (just metadata)
* **Derived From:** Program ID + unique market_id

---

### 3. **Vault Account**

* **Purpose:** Holds locked USDC/SOL for a market.
* **PDA:** `["vault", market_pda]`
* **Data Stored:**

  * Token account (SPL USDC)
  * Total pool
  * Total per option (for payout calculation)
* **Funds:** All user stakes for that market
* **Derived From:** Program ID + Market PDA

---

### 4. **UserBet Account**

* **Purpose:** Tracks an individual user’s bet on a market.
* **PDA:** `["user_bet", user_pubkey, market_pda]`
* **Data Stored:**

  * User public key
  * Option chosen
  * Amount staked
  * Claimed (bool)
* **Funds:** None (funds live in Vault)
* **Derived From:** Program ID + User public key + Market PDA

---

## 🔗 Visual Diagram

Here’s a **diagram showing the relationships** between these accounts:

```mermaid
graph TD
    A[Master Config PDA] -->|Admin authority| B[Market PDA]
    B --> C[Vault PDA]
    D[User Wallet] -->|Place Bet| C
    D -->|UserBet Record| E[UserBet PDA]
    C -->|Payout| D
    B -->|Settlement| E
    B -->|Stores metadata| C
```

### **Explanation:**

1. **Master Config PDA**: only holds admin authority and global settings.
2. **Market PDA**: metadata about each market.
3. **Vault PDA**: holds **all user stakes** for that market.
4. **UserBet PDA**: tracks **individual bets** (used for payout calculation and preventing double claims).
5. **User Wallet**: interacts with vault via signed transactions; signs bets and claims.
6. **Arrows:**

   * `Place Bet` → user funds go into vault
   * `UserBet Record` → smart contract logs bet metadata
   * `Payout` → vault sends funds back to winning user
   * `Settlement` → market PDA sets winning option, referenced by UserBet

---

### ✅ Key Points

* There is **no single account holding all funds**; each market has its **own vault**.
* **User bets** are tracked separately in PDAs, ensuring one claim per bet.
* **Master config PDA** acts as the **authority**, not as a wallet for funds.
* All token transfers are **directly from user → vault → payout**, no intermediate custodian.

---