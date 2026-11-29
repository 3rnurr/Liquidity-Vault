# Liquidity Vault

Учебный проект **Liquidity Vault на Solana**, разработанный с использованием Rust и Anchor Framework. Цель проекта — создание ончейн-хранилища токенов, в котором пользователи смогут размещать свои активы и получать share-токены, представляющие их долю в хранилище.

Проект разрабатывается поэтапно в рамках курса Solana Development (AlmaU). Разработка и проверка смарт-контракта выполняются в Solana Playground с использованием тестовой сети Devnet.

| Параметр | Значение |
|---|---|
| Программа (Devnet) | [`4kARV2uzCVH7j5LsKQ3dabgwaf4WgnVE885jaQsptUGm`](https://explorer.solana.com/address/4kARV2uzCVH7j5LsKQ3dabgwaf4WgnVE885jaQsptUGm?cluster=devnet) |
| Сеть | Solana Devnet |
| Фреймворк | Anchor |
| Язык | Rust |
| Среда разработки | Solana Playground |
| Кошелёк | Phantom |
| Этап разработки | Неделя 8 |

---

## Запуск и разработка

Проект создан и выполняется в [Solana Playground](https://beta.solpg.io/).

Основные действия для работы с проектом:

1. Открыть проект в Solana Playground.
2. Подключить Phantom Wallet и выбрать сеть Devnet.
3. Открыть `src/lib.rs`.
4. Нажать **Build** для компиляции программы.
5. Нажать **Deploy** для развёртывания программы в Devnet.
6. Открыть `client/client.ts` и нажать **Run** для выполнения клиентских инструкций.
7. Проверить созданные аккаунты и транзакции через Solana Explorer.

Приватные ключи и seed-фразы не хранятся в репозитории.

---

## Неделя 8 — каркас Vault

### Схема аккаунтов

```text
                  admin (кошелёк Phantom)
                           |
                           | подписывает транзакции
                           |
                           v
                  Liquidity Vault Program
                           |
                           |
                           v
                    Vault PDA
                           |
              +------------+------------+
              |            |            |
              |            |            |
          Asset Mint   Share Mint   Token Vault
              |            |            |
              |            |            |
          Базовый      Share-токен    Хранение
          токен        (доли Vault)   активов
                           |
                           |
                           v
                     User Card PDA
                           |
                           |
                    Информация о
                      пользователе
```

### Описание аккаунтов

| Аккаунт | Что хранит | Назначение |
|---|---|---|
| `Vault PDA` | Администратор, адреса токенов, общая сумма депозитов | Основное состояние хранилища |
| `User Card PDA` | Владелец аккаунта и сумма его депозитов | Персональная карточка пользователя |
| `Asset Mint` | Информация о базовом токене | Токен, который принимает Vault |
| `Share Mint` | Информация о share-токене | Токен, представляющий долю пользователя |
| `Token Vault` | Баланс базовых токенов | Хранение активов Vault |

### Реализованные инструкции

| Инструкция | Назначение |
|---|---|
| `initialize_vault` | Создаёт и инициализирует основной аккаунт Vault |
| `create_user_card` | Создаёт персональный аккаунт пользователя |
| `initialize_token_accounts` | Инициализирует Asset Mint, Share Mint и Token Vault |

### Как работает PDA

PDA (Program Derived Address) — специальный адрес, который вычисляется на основе seeds и Program ID.

В проекте PDA используются для создания аккаунтов, управляемых программой.

Основные преимущества:

- Не требуется отдельный приватный ключ для PDA.
- Программа может управлять своими аккаунтами.
- Адреса аккаунтов можно повторно вычислить по известным seeds.
- Доступ к управлению аккаунтами определяется логикой смарт-контракта.

---

### Devnet — созданные аккаунты

| Параметр | Адрес |
|---|---|
| Admin Wallet | `HsMmvr2eTYuU5LaudF7Sezh18vRSrffc2mcLa7x5MBMm` |
| Program ID | `4kARV2uzCVH7j5LsKQ3dabgwaf4WgnVE885jaQsptUGm` |
| Vault PDA | `9ZZCba5RJvhvop659hQRZywQHTm6WbigM871tPfYLGtV` |
| User Card PDA | `4itCfgA9P5XRAK2mZ2z4iScTJJkM3bJkQR7c1Ar67GeY` |
| Asset Mint | `DRTtM7jbkQTzocaftfm489T6m68F9ATSGbj7wAbEsweZ` |
| Share Mint | `2dJjpMRJBMnaBw27PavYUaYMyXthQnMw9HodzzGsGvTt` |
| Token Vault | `8myx7WKCf8d8eW6NUcQEzHUxcfsf6WxooDi8aRTwwDvD` |

### Проверка аккаунтов

Все созданные аккаунты доступны для проверки в Solana Explorer:

- [Program ID](https://explorer.solana.com/address/4kARV2uzCVH7j5LsKQ3dabgwaf4WgnVE885jaQsptUGm?cluster=devnet)
- [Vault PDA](https://explorer.solana.com/address/9ZZCba5RJvhvop659hQRZywQHTm6WbigM871tPfYLGtV?cluster=devnet)
- [User Card PDA](https://explorer.solana.com/address/4itCfgA9P5XRAK2mZ2z4iScTJJkM3bJkQR7c1Ar67GeY?cluster=devnet)
- [Asset Mint](https://explorer.solana.com/address/DRTtM7jbkQTzocaftfm489T6m68F9ATSGbj7wAbEsweZ?cluster=devnet)
- [Share Mint](https://explorer.solana.com/address/2dJjpMRJBMnaBw27PavYUaYMyXthQnMw9HodzzGsGvTt?cluster=devnet)
- [Token Vault](https://explorer.solana.com/address/8myx7WKCf8d8eW6NUcQEzHUxcfsf6WxooDi8aRTwwDvD?cluster=devnet)

### Выполненные транзакции

| Операция | Результат | Транзакция |
|---|---|---|
| Инициализация Vault | Успешно | [Explorer](https://explorer.solana.com/tx/2PtM6cBSPy7tmCe6UGboRi9PmnpDPcqr7WJGVjtMUCDX7ZjNRKorADDGVnVVB2R9taFt7kna9pe2YGm7qp4kdKoZ?cluster=devnet) |
| Создание User Card | Успешно | [Explorer](https://explorer.solana.com/tx/632Lbua42UBFgxicj3JLE353aU8ZAzwY1Jeg7tuFup9iTWpNECRAsnHXoje2Y265Dh5onTD3yRAid8ebbU2eEzdf?cluster=devnet) |
| Инициализация SPL Token Accounts | Успешно | [Explorer](https://explorer.solana.com/tx/5Fn8Pvnv3ZG6nCivAg8rC18c8b7rx7GZnFEqd2TxisorjajC6kHGPfczHg6JS3uFWXbf4kX3edsviU9P3ueWgVYJ?cluster=devnet) |

Программа успешно скомпилирована и развёрнута в Solana Devnet.

### Структура проекта

Текущая структура проекта в Solana Playground:

```text
Liquidity-Vault/
│
├── src/
│   └── lib.rs
│
├── client/
│   └── client.ts
│
└── tests/
    └── anchor.test.ts
```

Назначение файлов:

- `src/lib.rs` — основной смарт-контракт на Rust, инструкции и структуры аккаунтов.
- `client/client.ts` — клиентские инструкции для взаимодействия с программой.
- `tests/anchor.test.ts` — файл тестов Anchor.

### Проверьте себя

**1. Что такое Vault PDA?**

Это адрес основного аккаунта хранилища, который вычисляется программой. Он содержит основные параметры Vault и используется для управления его состоянием.

**2. Для чего нужен User Card PDA?**

Он хранит информацию о конкретном пользователе и позволяет программе учитывать его участие в хранилище.

**3. Чем Asset Mint отличается от Share Mint?**

Asset Mint определяет базовый токен, который принимает хранилище. Share Mint определяет токен, представляющий долю пользователя в Vault.

**4. Для чего нужен Token Vault?**

Он используется для хранения базовых SPL-токенов, которые принадлежат хранилищу.

**5. Почему используется Devnet?**

Devnet позволяет разрабатывать, развёртывать и тестировать смарт-контракты без использования реальных средств основной сети Solana.

---

## Дальнейшая разработка

| Неделя | Задачи |
|---|---|
| 9 | Реализация депозитов и выпуска Share Token |
| 10 | Реализация вывода средств и CPI |
| 11 | Создание AMM / Raydium CLMM Pool |
| 12 | Реализация Swap через Raydium |
| 13 | Управление CLMM-позицией и сбор комиссий |
| 14 | Разработка Frontend и интеграция Phantom Wallet |
| 15 | Финальное тестирование, исправление ошибок и демонстрация проекта |

*Следующие этапы будут добавляться в README после реализации и проверки соответствующих функций.*

---

## Полезные ресурсы

- [Solana Documentation](https://solana.com/docs)
- [Anchor Framework](https://www.anchor-lang.com/)
- [Solana Playground](https://beta.solpg.io/)
- [Solana Explorer — Devnet](https://explorer.solana.com/?cluster=devnet)
- [Phantom Wallet](https://phantom.com/)

---

**Проект:** Liquidity Vault  
**Университет:** AlmaU  
**Курс:** Solana Development  
**Сеть:** Solana Devnet  
**Текущий этап:** Неделя 8
