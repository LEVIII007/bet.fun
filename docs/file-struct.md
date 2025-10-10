Here’s your **entire smart contract layout** and what each file will contain — **clear, structured, no filler** 👇

---

## 🧱 Top-Level Overview

```
programs/
└── betting-program/
    ├── Cargo.toml
    ├── Xargo.toml
    └── src/
        ├── lib.rs
        ├── state/
        │   ├── config.rs
        │   ├── market.rs
        │   ├── vault.rs
        │   └── user_bet.rs
        ├── instructions/
        │   ├── initialize_config.rs
        │   ├── create_market.rs
        │   ├── place_bet.rs
        │   ├── settle_market.rs
        │   ├── claim_reward.rs
        │   └── close_market.rs
        └── errors.rs
```

---

## 🔹 `src/lib.rs`

**Purpose:**
Acts as the **program entrypoint** and defines all instructions exposed to the Solana runtime.

**Contents:**

* Module imports (`mod state; mod instructions; mod errors;`)
* The `#[program]` module defining:

  * `initialize_config`
  * `create_market`
  * `place_bet`
  * `settle_market`
  * `claim_reward`
  * `close_market`
* Each function simply calls the corresponding handler in `instructions/`.

---

## 🔹 `src/state/`

Holds **persistent account structures (PDAs)** that are stored on-chain.

### `config.rs`

* Defines the **Config PDA**, containing:

  * `admin` pubkey
  * `fee_bps`
  * `is_initialized`
* This PDA represents **the global authority** of the app.

### `market.rs`

* Defines the **Market PDA**, containing:

  * `question` (prediction topic)
  * `options` (vector of strings)
  * `creator` (pubkey)
  * `vault` (PDA address)
  * `deadline` (timestamp)
  * `settled` (bool)
  * `winning_option` (u8)
* Represents **a single prediction market**.

### `vault.rs`

* Defines the **Vault PDA**, containing:

  * `market` pubkey (its parent)
  * `total_staked_per_option` (vector of u64s)
  * `total_staked_overall` (u64)
* Tracks **the pool of funds for each market**.
* Actual USDC tokens live in a **token account** owned by this vault PDA.

### `user_bet.rs`

* Defines **UserBet PDA**, containing:

  * `user` pubkey
  * `market` pubkey
  * `option_index`
  * `amount`
  * `claimed` (bool)
* Represents a **single user’s bet** on a specific market.

---

## 🔹 `src/instructions/`

Each file represents one **user-callable instruction** —
it defines:

1. The **context struct** (`#[derive(Accounts)]`)
2. The **handler function** (`pub fn handler(...)`)

---

### `initialize_config.rs`

**Purpose:**
Creates the **Config PDA** and sets your master admin wallet + fee structure.
Called **once** by you (the platform admin).

**Key actions:**

* Initialize config PDA (seed = `"config"`)
* Set admin = signer
* Set default fee rate

---

### `create_market.rs`

**Purpose:**
Creates a **new prediction market** and its associated **vault**.

**Key actions:**

* Initialize Market PDA (seed = `["market", market_id]`)
* Initialize Vault PDA (seed = `["vault", market_pda]`)
* Store question, options, deadline
* Assign creator = signer

---

### `place_bet.rs`

**Purpose:**
Allows a user to **stake USDC** on a market outcome.

**Key actions:**

* Create or update UserBet PDA (`["user_bet", user, market]`)
* Transfer `amount` of USDC from user → vault’s token account
* Update vault’s total per option

---

### `settle_market.rs`

**Purpose:**
Executed by **admin** after deadline expires to declare the winning option.

**Key actions:**

* Verify caller = config.admin
* Mark market as `settled = true`
* Set `winning_option`
* Compute payout ratios (if needed)

---

### `claim_reward.rs`

**Purpose:**
Allows a **winning user** to claim their share of vault funds.

**Key actions:**

* Verify market is settled
* Check user’s `UserBet.option_index == Market.winning_option`
* Calculate payout = (user.amount / total_winning_pool) × vault.total_staked
* Transfer USDC from vault → user
* Mark `user_bet.claimed = true`

---

### `close_market.rs`

**Purpose:**
Optional cleanup step — used by admin to close and reclaim rent for settled markets.

**Key actions:**

* Verify market is settled
* Close vault + market PDAs (return lamports to admin)

---

## 🔹 `src/errors.rs`

**Purpose:**
Holds all reusable program errors in a clean, Anchor-friendly way.

**Examples:**

```rust
#[error_code]
pub enum BettingError {
    #[msg("Unauthorized: Only admin can call this")]
    Unauthorized,
    #[msg("Market already settled")]
    AlreadySettled,
    #[msg("Market not settled yet")]
    NotSettled,
    #[msg("Invalid bet amount")]
    InvalidAmount,
    #[msg("Deadline not reached")]
    DeadlineNotReached,
}
```

---

## 🧠 Summary: File Responsibilities

| File                | Responsibility                     |
| ------------------- | ---------------------------------- |
| `lib.rs`            | Entry points and routing           |
| `state/config.rs`   | Admin config + global authority    |
| `state/market.rs`   | Market metadata                    |
| `state/vault.rs`    | Fund pool state                    |
| `state/user_bet.rs` | Individual user’s bet record       |
| `instructions/*.rs` | Handlers for every on-chain action |
| `errors.rs`         | Shared error codes                 |