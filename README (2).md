<div align="center">
  <img src="https://upload.wikimedia.org/wikipedia/en/b/b9/Solana_logo.png" alt="Solana Logo" width="300" />
  <h1>Solana Anchor Smart Contract Starter</h1>
  <p>A production-ready Rust + Anchor smart contract boilerplate for Solana devnet.</p>
</div>

---

## 🚀 Overview

This repository provides a secure, well-structured Solana smart contract built using the **Anchor** framework. It implements user initialization and data management with robust access control.

### ✨ Features

- **Program Derived Addresses (PDAs)**: Automatically securely derives accounts for users.
- **Secure Updates**: Allows users to update their stored `data` cleanly and securely.
- **Access Control via Macros**: Utilizes `has_one` to strictly restrict updates to the authorized owner.
- **Custom Error Handling**: Includes custom `ErrorCode` enums for transparent unauthorized attempts.

---

## 📂 Project Structure

| File Path | Description |
|-----------|-------------|
| `programs/solana-contract-starter/src/lib.rs` | The core Rust smart contract source code. |
| `Anchor.toml` | The Anchor configuration targeting the `devnet` cluster. |

---

## 💻 Code Highlights

### Smart Initialization
The initialization allocates the strict necessary space: `8 (discriminator) + 32 (pubkey) + 8 (u64) + 1 (u8)` bytes and caches the `bump` seed.

```rust
#[derive(Accounts)]
pub struct InitializeUser<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + 32 + 8 + 1,
        seeds = [b"user", user.key().as_ref()],
        bump
    )]
    pub user_account: Account<'info, UserAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}
```

### Authorization Enforcement
The contract enforces authority checks concisely using Anchor's declarative macros.

```rust
#[derive(Accounts)]
pub struct UpdateData<'info> {
    #[account(
        mut,
        has_one = authority @ ErrorCode::UnauthorizedUpdate,
        seeds = [b"user", authority.key().as_ref()],
        bump = user_account.bump
    )]
    pub user_account: Account<'info, UserAccount>,
    pub authority: Signer<'info>,
}
```
This guarantees that **only** the specified `authority` (the account owner) can execute state mutations, neutralizing unauthorized access vectors.

---

## 🛠 Installation & Deployment

1. **Install Anchor**
   Make sure you have the [Anchor CLI](https://www.anchor-lang.com/docs/installation) installed.
   ```bash
   cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
   avm install latest
   avm use latest
   ```

2. **Build the Program**
   Compile the contract and generate the IDL.
   ```bash
   anchor build
   ```

3. **Deploy to Devnet**
   Deploy your smart contract to the Solana Devnet.
   ```bash
   anchor deploy
   ```
