# Solana Liquidity Vault

## Описание проекта

Solana Liquidity Vault — это децентрализованное приложение, разработанное на блокчейне Solana с использованием языка Rust и фреймворка Anchor.

Проект реализует механизм управления токенами в хранилище (Vault). Пользователь может внести Asset Tokens, получить взамен Share Tokens, а затем вывести свои активы, сжигая полученные Share Tokens.

Разработка и тестирование проекта выполнялись в Solana Playground в сети Solana Devnet.

## Используемые технологии

- Solana Blockchain
- Rust
- Anchor Framework
- Solana Playground
- SPL Token Program
- TypeScript
- Program Derived Addresses (PDA)
- Cross-Program Invocation (CPI)

## Информация о программе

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

## Архитектура проекта

Программа состоит из следующих основных компонентов:

- **VaultState** — хранит состояние хранилища и общее количество внесённых активов.
- **UserCard** — хранит информацию о внесённых пользователем средствах.
- **Asset Mint** — токен, который пользователь вносит в хранилище.
- **Share Mint** — токен доли, выдаваемый пользователю при внесении активов.
- **Token Vault** — Associated Token Account, контролируемый через Vault PDA.

Vault PDA используется в качестве полномочий для выполнения переводов токенов из хранилища.

## Реализованный функционал

### Week 8 — Инициализация Vault

Реализована первоначальная настройка хранилища:

- `initialize_vault` — создание и инициализация состояния Vault.
- `create_user_card` — создание пользовательского аккаунта.
- `initialize_token_accounts` — создание необходимых токен-аккаунтов.

Также созданы Asset Mint, Share Mint, Vault PDA и связанные токен-аккаунты.

### Week 9 — Внесение активов (Deposit)

Реализована инструкция `deposit(amount: u64)`.

Основные этапы работы:

1. Получение количества токенов, которое пользователь хочет внести.
2. Расчёт количества Share Tokens для выдачи пользователю.
3. Перевод Asset Tokens с пользовательского аккаунта в Vault через CPI.
4. Выпуск Share Tokens через CPI `MintTo`.
5. Обновление данных Vault и User Card.

Формула расчёта долей:

Для первого пополнения:

`shares = amount`

Для последующих пополнений:

`shares = amount * total_shares / total_deposited`

**Подтверждённая транзакция Deposit:**

[Открыть транзакцию Deposit в Solana Explorer](https://explorer.solana.com/tx/4GKLpyYanY9VyZEsENupxyksN4xh1wTLRFBhDpxL29eBsu1E1SKcuRV8GQoBnp1aWetu21Ju8WnauCrM8voTi2wa?cluster=devnet)

Результаты проверки:

- Внесено 10 Asset Tokens.
- Выпущено 10 Share Tokens.
- Баланс пользователя уменьшился со 100 до 90 Asset Tokens.
- Баланс Vault увеличился с 0 до 10 Asset Tokens.

### Week 10 — Вывод активов (Withdraw)

Реализована инструкция `withdraw(shares: u64)`.

Основные этапы работы:

1. Получение количества Share Tokens, которые пользователь хочет обменять.
2. Расчёт соответствующего количества Asset Tokens.
3. Сжигание Share Tokens пользователя через CPI `Burn`.
4. Перевод Asset Tokens из Vault на пользовательский аккаунт через `TransferChecked`.
5. Использование подписей Vault PDA для авторизации перевода.
6. Обновление `total_deposited` и суммы внесённых средств пользователя.

Формула расчёта вывода:

`amount = shares * total_deposited / total_shares`

В инструкции предусмотрены проверки нулевого количества токенов, недостаточного количества Share Tokens, пустого хранилища и ошибок арифметических вычислений.

**Подтверждённая транзакция Withdraw:**

[Открыть транзакцию Withdraw в Solana Explorer](https://explorer.solana.com/tx/2YaaBkzobSFvTEgzY2u8TnHhxLhVGo2AP7mUNS2dCedddzme58brPcHXN22AFE4yZNWbD1FA9RNxmRxec3PWuk6k?cluster=devnet)

Результаты проверки:

- Сожжено 10 Share Tokens.
- Возвращено пользователю 10 Asset Tokens.
- Баланс пользователя увеличился с 90 до 100 Asset Tokens.
- Баланс Share Tokens уменьшился с 10 до 0.
- Баланс Vault уменьшился с 10 до 0 Asset Tokens.
- Общее предложение Share Mint уменьшилось с 10 до 0.

Транзакция завершилась успешно, без ошибок выполнения. Обе CPI-операции подтверждены в логах транзакции.

## Результаты тестирования

| Проверка | Результат |
|---|---|
| Инициализация Vault | Успешно |
| Создание User Card | Успешно |
| Создание токен-аккаунтов | Успешно |
| Выполнение Deposit | Успешно |
| Выпуск Share Tokens | Успешно |
| Перевод Asset Tokens в Vault | Успешно |
| Выполнение Withdraw | Успешно |
| Сжигание Share Tokens | Успешно |
| Перевод Asset Tokens из Vault | Успешно |
| Проверка транзакций | Успешно |

## Итоговые балансы

После выполнения операций Deposit и Withdraw получены следующие результаты:

| Аккаунт | Итоговый баланс |
|---|---:|
| User Asset Tokens | 100 |
| User Share Tokens | 0 |
| Vault Asset Tokens | 0 |
| Share Mint Supply | 0 |

Итоговые значения подтверждены данными `preTokenBalances` и `postTokenBalances` транзакции Withdraw в Solana Devnet.

## Среда разработки

Для разработки и тестирования использовались:

- Solana Playground: https://beta.solpg.io/
- Solana Explorer: https://explorer.solana.com/
- Solana Devnet

## Заключение

В рамках Weeks 8–10 была создана основа Solana Liquidity Vault и реализованы основные операции внесения и вывода активов.

В ходе разработки были продемонстрированы:

- Работа с SPL Token Program.
- Выпуск и сжигание токенов.
- Переводы токенов между аккаунтами.
- Использование Program Derived Addresses (PDA).
- Выполнение Cross-Program Invocation (CPI).
- Проверка транзакций и балансов в Solana Devnet.

Инструкции Deposit и Withdraw успешно развернуты и протестированы в Solana Devnet. Результаты операций доступны в Solana Explorer.
