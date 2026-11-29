# Solana Liquidity Vault

## Описание проекта

Solana Liquidity Vault — программа для управления токенами в хранилище (Vault) на блокчейне Solana. Пользователь вносит Asset Tokens, получает Share Tokens, а при выводе сжигает доли и получает соответствующее количество активов обратно.

Проект разработан на Rust с использованием Anchor и SPL Token Program. Программа развернута в Solana Devnet; операции Deposit и Withdraw проверены по данным транзакций в Solana Explorer.

## Технологии

- Solana Devnet
- Rust
- Anchor Framework 0.29
- SPL Token Program
- TypeScript
- Program Derived Addresses (PDA)
- Cross-Program Invocation (CPI)

## Данные программы

| Параметр | Значение |
|---|---|
| Сеть | Solana Devnet |
| Program ID | `4kARV2uzCVH7j5LsKQ3dabgwaf4WgnVE885jaQsptUGm` |
| Admin Wallet | `HsMmvr2eTYuU5LaudF7Sezh18vRSrffc2mcLa7x5MBMm` |
| Vault PDA | `9ZZCba5RJvhvop659hQRZywQHTm6W6bigM871tPfYLGtV` |
| User Card PDA | `4itCfgA9P5XRAK2mZ2z4iScTJJkM3bJkQR7c1Ar67GeY` |
| Asset Mint | `DRTtM7jbkQTzocaftfm489T6m68F9ATSGbj7wAbEsweZ` |
| Share Mint | `2dJjpMRJBMnaBw27PavYUaYMyXthQnMw9HodzzGsGvTt` |
| Token Vault ATA | `8myx7WKCf8d8eW6NUcQEzHUxcfsf6WxooDi8aRTwwDvD` |

## Архитектура

- **VaultState** — хранит администратора, адреса Mint и общее количество внесённых активов.
- **UserCard** — хранит владельца и сумму его учтённых депозитов.
- **Asset Mint** — Mint вносимого актива.
- **Share Mint** — Mint долей, выпускаемых при депозите.
- **Token Vault** — Associated Token Account, принадлежащий Vault PDA.

## Реализованные этапы

### Week 8 — Инициализация

Реализованы инструкции:

- `initialize_vault` — создание состояния Vault PDA.
- `create_user_card` — создание пользовательского аккаунта UserCard.
- `initialize_token_accounts` — настройка Mint и Token Vault.

### Week 9 — Внесение активов (Deposit)

Инструкция `deposit(amount: u64)` выполняет следующие действия:

1. Проверяет, что сумма депозита больше нуля.
2. Рассчитывает количество Share Tokens.
3. Переводит Asset Tokens пользователя в Token Vault через CPI `TransferChecked`.
4. Выпускает Share Tokens через CPI `MintTo`, используя подпись Vault PDA.
5. Обновляет `vault.total_deposited` и `user_card.deposited_amount`.

Для первого депозита количество долей равно количеству внесённых токенов. Для последующих депозитов применяется пропорциональный расчёт:

`shares = amount * total_shares / total_deposited`

**Подтверждённая транзакция:**

[Открыть Deposit в Solana Explorer](https://explorer.solana.com/tx/4GKLpyYanY9VyZEsENupxyksN4xh1wTLRFBhDpxL29eBsu1E1SKcuRV8GQoBnp1aWetu21Ju8WnauCrM8voTi2wa?cluster=devnet)

По результатам транзакции внесено 10 Asset Tokens и выпущено 10 Share Tokens. Баланс пользователя изменился с 100 до 90 Asset Tokens, баланс Vault — с 0 до 10.

### Week 10 — Вывод активов (Withdraw)

Инструкция `withdraw(shares: u64)` выполняет следующие действия:

1. Проверяет количество Share Tokens для погашения.
2. Рассчитывает сумму возвращаемых Asset Tokens по доле пользователя в общем предложении Share Tokens.
3. Сжигает Share Tokens пользователя через CPI `Burn`.
4. Переводит Asset Tokens из Token Vault пользователю через CPI `TransferChecked`.
5. Использует подпись Vault PDA для авторизации перевода из хранилища.
6. Обновляет `vault.total_deposited` и `user_card.deposited_amount`.

Формула расчёта:

`amount = shares * total_deposited / total_shares`

Предусмотрены проверки нулевой суммы вывода, отсутствия долей, пустого Vault, недостаточного количества долей, переполнения вычислений и недостаточного учтённого депозита пользователя.

**Подтверждённая транзакция:**

[Открыть Withdraw в Solana Explorer](https://explorer.solana.com/tx/2YaaBkzobSFvTEgzY2u8TnHhxLhVGo2AP7mUNS2dCedddzme58brPcHXN22AFE4yZNWbD1FA9RNxmRxec3PWuk6k?cluster=devnet)

Транзакция завершилась без ошибки (`meta.err = null`). В логах программы подтверждены обе CPI-операции: сжигание 10 000 000 raw units Share Tokens и возврат 10 000 000 raw units Asset Tokens.

## Итоговая проверка балансов

| Аккаунт | До Withdraw | После Withdraw |
|---|---:|---:|
| User Asset Tokens | 90 | 100 |
| User Share Tokens | 10 | 0 |
| Vault Asset Tokens | 10 | 0 |
| Share Mint Supply | 10 | 0 |

Значения подтверждены полями `preTokenBalances` и `postTokenBalances` транзакции Withdraw в Solana Devnet.

## Структура проекта

```text
programs/liquidity-vault/src/lib.rs  — программа на Rust
client/client.ts                    — клиентский скрипт проверки транзакции
tests/anchor.ts                     — тестовый файл Anchor (требует актуализации)
Anchor.toml                         — конфигурация Anchor
Cargo.toml                          — конфигурация Rust workspace
```

## Разработка и запуск

Проект создавался и развёртывался через [Solana Playground](https://beta.solpg.io/). Для просмотра подтверждённых операций используйте [Solana Explorer](https://explorer.solana.com/?cluster=devnet).

Для локального запуска через Anchor CLI потребуется настроить Devnet RPC и локальный кошелёк, а также сгенерировать типы/IDL для используемой версии программы. Не запускайте инструкции инициализации повторно для уже созданных PDA и Mint.

## Заключение

В рамках Weeks 8–10 реализованы и проверены инициализация Vault, внесение активов и вывод активов. Проект демонстрирует работу с SPL Token Program, выпуск и сжигание токенов, CPI и авторизацию операций с помощью PDA.
