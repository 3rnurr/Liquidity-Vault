# Solana Liquidity Vault

**Solana Liquidity Vault** — смарт-контракт для управления ликвидностью и пользовательскими депозитами в блокчейне Solana. Проект реализован на Rust с использованием Anchor Framework и развёрнут в Solana Devnet.

На текущем этапе реализованы и протестированы инициализация Vault, создание пользовательских аккаунтов, управление SPL Token Accounts, внесение депозитов и выпуск Share Tokens.

---

## 1. Информация о проекте

| Параметр | Значение |
|---|---|
| Project | Solana Liquidity Vault |
| Blockchain | Solana |
| Network | Devnet |
| Language | Rust |
| Framework | Anchor |
| Token Standard | SPL Token |
| Development Environment | Solana Playground |
| Current Progress | Week 9 |

## 2. Program Addresses

Все аккаунты проекта созданы в Solana Devnet.

| Account | Address |
|---|---|
| Program ID | `4kARV2uzCVH7j5LsKQ3dabgwaf4WgnVE885jaQsptUGm` |
| Admin Wallet | `HsMmvr2eTYuU5LaudF7Sezh18vRSrffc2mcLa7x5MBMm` |
| Vault PDA | `9ZZCba5RJvhvop659hQRZywQHTm6WbigM871tPfYLGtV` |
| User Card PDA | `4itCfgA9P5XRAK2mZ2z4iScTJJkM3bJkQR7c1Ar67GeY` |
| Asset Mint | `DRTtM7jbkQTzocaftfm489T6m68F9ATSGbj7wAbEsweZ` |
| Share Mint | `2dJjpMRJBMnaBw27PavYUaYMyXthQnMw9HodzzGsGvTt` |
| Token Vault | `8myx7WKCf8d8eW6NUcQEzHUxcfsf6WxooDi8aRTwwDvD` |

## 3. Project Architecture

Проект использует PDA (Program Derived Addresses) для управления состоянием Vault и пользовательскими данными.

Основные аккаунты:

- **VaultState** — хранит администратора, адреса Asset Mint и Share Mint, а также общую сумму депозитов.
- **UserCard** — хранит владельца аккаунта и сумму его депозитов.
- **Asset Mint** — SPL Token Mint для активов, вносимых пользователями.
- **Share Mint** — SPL Token Mint для выпуска долей Vault.
- **Token Vault** — Associated Token Account, принадлежащий Vault PDA.
- **User Token Account** — пользовательский аккаунт для Asset Tokens.
- **User Share Account** — пользовательский аккаунт для Share Tokens.

### Account Relationships

```text
                 Solana Program
                       |
                       |
                  Vault PDA
                       |
          +------------+------------+
          |            |            |
      VaultState   Token Vault   Share Mint
          |            |            |
          |            |        Share Tokens
          |            |
          |       Asset Tokens
          |
       User Card
          |
      User Wallet
          |
    +-----+------+
    |            |
 Asset ATA    Share ATA
```

## 4. Implemented Instructions

### Week 8 — Vault Initialization

На первом этапе реализованы основные механизмы создания Vault.

**Implemented instructions:**

- `initialize_vault` — инициализация Vault и сохранение основных параметров.
- `create_user_card` — создание персонального аккаунта пользователя.
- `initialize_token_accounts` — инициализация Mint и Token Vault аккаунтов.

**Completed operations:**

- Создание Vault PDA.
- Создание User Card PDA.
- Создание Asset Mint.
- Создание Share Mint.
- Настройка authority для Share Mint.
- Создание Token Vault.

### Week 9 — Deposit Implementation

На втором этапе реализована функция внесения активов в Vault.

**Instruction:**

`deposit(amount: u64)`

Основные операции:

1. Проверка суммы депозита.
2. Расчёт количества Share Tokens.
3. Перевод Asset Tokens с пользовательского ATA в Token Vault.
4. Выпуск Share Tokens на пользовательский ATA.
5. Обновление `total_deposited` в VaultState.
6. Обновление `deposited_amount` в UserCard.

**Share Calculation**

При первом депозите:

```text
shares = amount
```

При последующих депозитах:

```text
shares = amount * total_shares / total_deposited
```

Также реализованы проверки нулевого депозита, переполнения арифметики и нулевого количества рассчитываемых Shares.

## 5. Security and Validation

В программе используются следующие механизмы:

- PDA-based account validation.
- Проверка владельца User Card.
- Проверка соответствия Mint.
- Проверка Token Account authority.
- Проверка authority для выпуска Share Tokens.
- CPI-вызовы SPL Token Program.
- Проверка нулевого значения депозита.
- Безопасные арифметические операции с проверкой переполнения.

Для выпуска Share Tokens используется подпись от имени Vault PDA с помощью signer seeds.

## 6. Deposit Test Results

Функция `deposit` была успешно протестирована в Solana Devnet.

**Test scenario:**

- Начальный баланс пользователя: 100 Asset Tokens.
- Сумма депозита: 10 Asset Tokens.
- Decimals: 6.
- Первоначальный баланс Share Tokens: 0.

**Actual results:**

| Metric | Before | After |
|---|---:|---:|
| User Asset Balance | 100 | 90 |
| User Share Balance | 0 | 10 |
| Vault Asset Balance | 0 | 10 |
| Asset Mint Supply | 100 | 100 |
| Share Mint Supply | 0 | 10 |

<details>
<summary>Deposit transaction details</summary>

- Transaction status: Success
- Transaction error: null
- Deposited amount: 10,000,000
- Shares minted: 10,000,000
- TransferChecked: Success
- MintTo: Success

</details>

**Verified transaction:**

[View Deposit Transaction in Solana Explorer](https://explorer.solana.com/tx/4GKLpyYanY9VyZEsENupxyksN4xh1wTLRFBhDpxL29eBsu1E1SKcuRV8GQoBnp1aWetu21Ju8WnauCrM8voTi2wa?cluster=devnet)

**Asset ATA creation:**

[View Asset ATA Transaction](https://explorer.solana.com/tx/BGqVkLqwDUVysLVmJww3p9F4XqgTroCDb3VLEM2giTAEV3gMk5AeefJVztMz8wbNMwNFcywHaYH37AntFcberdw?cluster=devnet)

**Share ATA creation:**

`5yw3VqE5nbHVRj5QvgKE7oHt83yVLq1RfJWmHVV7UzWQwmCfoUibuw47FuDQXNrsyxrYe6Tv3vuYrL6Vh94rh61X`

## 7. Development Environment

Проект разрабатывается в Solana Playground.

Environment:
- Solana Devnet
- Rust
- Anchor Framework
- Solana Web3.js
- SPL Token
- TypeScript Client

Development platform:

https://beta.solpg.io/

Solana Explorer:

https://explorer.solana.com/?cluster=devnet

## 8. Project Structure

```text
solana-liquidity-vault/
│
├── programs/
│   └── liquidity_vault/
│       └── src/
│           └── lib.rs
│
├── tests/
│
├── client.ts
│
└── README.md
```

*Структура показывает логическое расположение основных файлов проекта в среде разработки.*

## 9. Current Development Status

| Week | Task | Status |
|---|---|---|
| Week 8 | Vault Initialization | Completed |
| Week 9 | Deposit Implementation | Completed |
| Week 10+ | Future Development | Planned |

## 10. Conclusion

На текущем этапе Solana Liquidity Vault успешно развёрнут в Solana Devnet. Реализованы базовые механизмы управления Vault, создания пользовательских аккаунтов, обработки депозитов и выпуска Share Tokens.

Функция Deposit прошла проверку реальной транзакцией в блокчейне. Перевод активов, выпуск долей и изменение балансов подтверждены данными Solana Explorer.

Проект продолжает развиваться в рамках следующих этапов разработки.
