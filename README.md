# Liquidity Vault на Solana — Отчёт по неделям 8–11

## О проекте

**Liquidity Vault** — учебный проект на блокчейне Solana. Пользователи вносят базовый токен в общее хранилище и получают share-токены, подтверждающие их долю в Vault. Администратор управляет ликвидностью и взаимодействием с CLMM-пулом Raydium.

Проект реализован на Anchor и протестирован в сети Solana Devnet.

### Основная информация

| Параметр | Значение |
|---|---|
| Blockchain | Solana |
| Network | Devnet |
| Framework | Anchor 1.2.2 |
| Язык смарт-контракта | Rust |
| Клиентские скрипты | TypeScript |
| DEX | Raydium CLMM |
| Program ID | `GqGcTQX5i4jFswehhzPpmTpZw8ajPPkqJv1V3XVQMRF1` |
| Admin wallet | `A8KgRCLXAqAEKrxjYr3mgforwTMXQrBKk7bEVZ8FLU6k` |

**Полезные ссылки:**
- [GitHub — Liquidity Vault](https://github.com/tgrrip/liquidity-vault)
- [Program ID в Solana Explorer](https://explorer.solana.com/address/GqGcTQX5i4jFswehhzPpmTpZw8ajPPkqJv1V3XVQMRF1?cluster=devnet)
- [Файл с адресами Devnet](https://github.com/tgrrip/liquidity-vault/blob/main/deployments/devnet.json)

---

# Week 8 — Создание базовой архитектуры Vault

## Цель недели

Создать основу смарт-контракта Liquidity Vault, определить архитектуру аккаунтов, настроить PDA и развернуть программу в Solana Devnet.

## Выполненная работа

1. Создана базовая структура Anchor-программы.
2. Настроен Program ID и выполнен deploy в Devnet.
3. Реализована инструкция `create_vault` для создания хранилища.
4. Реализована инструкция `open_member` для создания пользовательской карточки.
5. Настроена связь между администратором, Vault и пользовательскими аккаунтами.
6. Определены полномочия для управления токенами и аккаунтами.

## Архитектура аккаунтов

В проекте используются следующие аккаунты:

| Аккаунт | Назначение |
|---|---|
| `Vault` | Основное состояние хранилища: администратор, базовый токен, Share Mint, резерв и общие показатели |
| `share_mint` | Mint для выпуска пользовательских share-токенов |
| `base_reserve` | Token Account для хранения внесённых пользователями токенов |
| `Member` | Индивидуальная карточка пользователя с информацией о его депозите |

### PDA и Seeds

Для создания аккаунтов используются Program Derived Addresses:

- Vault: `["vault", base_mint]`
- Share Mint: `["share_mint", vault]`
- Base Reserve: `["reserve", vault, base_mint]`
- Member: `["member", vault, user]`

PDA позволяют программе детерминированно получать адреса аккаунтов. Управление токенами Vault выполняется через PDA, а не напрямую через кошелёк администратора.

## Адреса Devnet

| Компонент | Адрес | Solana Explorer |
|---|---|---|
| Program ID | `GqGcTQX5i4jFswehhzPpmTpZw8ajPPkqJv1V3XVQMRF1` | [Открыть](https://explorer.solana.com/address/GqGcTQX5i4jFswehhzPpmTpZw8ajPPkqJv1V3XVQMRF1?cluster=devnet) |
| Admin Wallet | `A8KgRCLXAqAEKrxjYr3mgforwTMXQrBKk7bEVZ8FLU6k` | [Открыть](https://explorer.solana.com/address/A8KgRCLXAqAEKrxjYr3mgforwTMXQrBKk7bEVZ8FLU6k?cluster=devnet) |
| Base Mint (VLT) | `Ez3kVtFG4ToLLxPQJm7QAN9D56wk4q7jayJUVCgnxtDc` | [Открыть](https://explorer.solana.com/address/Ez3kVtFG4ToLLxPQJm7QAN9D56wk4q7jayJUVCgnxtDc?cluster=devnet) |
| Vault PDA | `5kZMpxudvNjrSeGjjC8CzFaYFujCNeVCNSiiZpwpVfEA` | [Открыть](https://explorer.solana.com/address/5kZMpxudvNjrSeGjjC8CzFaYFujCNeVCNSiiZpwpVfEA?cluster=devnet) |
| Share Mint | `Hmn9EURwypQbfq2omndCtm1FmtmX3zpxJcUiPa3Ged99` | [Открыть](https://explorer.solana.com/address/Hmn9EURwypQbfq2omndCtm1FmtmX3zpxJcUiPa3Ged99?cluster=devnet) |
| Base Reserve | `7vWXmrsw89u5J53z4uUtfCErp6jY5iDmJswGaYugJ9wM` | [Открыть](https://explorer.solana.com/address/7vWXmrsw89u5J53z4uUtfCErp6jY5iDmJswGaYugJ9wM?cluster=devnet) |
| Admin Member | `6qhzTvCDL75CjMdzuofLdRU3mfx4jJrsXjUxjmaLRtp3` | [Открыть](https://explorer.solana.com/address/6qhzTvCDL75CjMdzuofLdRU3mfx4jJrsXjUxjmaLRtp3?cluster=devnet) |

## Транзакции

| Операция | Signature | Solana Explorer |
|---|---|---|
| Создание Vault (`create_vault`) | `5RTVTyMihsNCfAYL9SiKswcRF35PQHDoPUCehuXrFAUwd8fpDkQF4UNgEg4uvMyhM4iGJKAbB56t2vdxAV2qexBf` | [Открыть транзакцию](https://explorer.solana.com/tx/5RTVTyMihsNCfAYL9SiKswcRF35PQHDoPUCehuXrFAUwd8fpDkQF4UNgEg4uvMyhM4iGJKAbB56t2vdxAV2qexBf?cluster=devnet) |
| Создание карточки (`open_member`) | `3rmaynWr6RxWZZeSccNzLtrQf76Qfhmig7rn5ZizuhQf3hV5EX6QP49XrjDSnRV5W6iasEfqsCSxGGTPxdY9P3ko` | [Открыть транзакцию](https://explorer.solana.com/tx/3rmaynWr6RxWZZeSccNzLtrQf76Qfhmig7rn5ZizuhQf3hV5EX6QP49XrjDSnRV5W6iasEfqsCSxGGTPxdY9P3ko?cluster=devnet) |

## Результат недели

Развернута базовая программа Liquidity Vault. Созданы основные PDA-аккаунты, определена архитектура хранения токенов и пользовательских данных. Подготовлена основа для реализации депозитов и выпуска share-токенов.

---

# Week 9 — Реализация Deposit и Share Tokens

## Цель недели

Реализовать механизм внесения токенов в Vault и автоматический выпуск share-токенов, отражающих долю пользователя в общем хранилище.

## Выполненная работа

1. Реализована инструкция `deposit(amount)`.
2. Добавлен перевод базовых токенов пользователя в `base_reserve`.
3. Реализован расчёт количества share-токенов.
4. Добавлен выпуск share-токенов через Token Program CPI.
5. Реализовано обновление `Vault.total_deposited` и `Member.deposited`.
6. Добавлены проверки нулевого депозита и корректности пользовательской карточки.

## Логика Deposit

Инструкция `deposit(amount)` выполняет три основных действия:

1. Рассчитывает количество Shares до перевода токенов.
2. Переводит токены пользователя в резерв Vault через `TransferChecked`.
3. Выпускает share-токены через `MintTo`.

### Формула расчёта Shares

Для первого вкладчика:

`shares = amount`

Для последующих вкладчиков:

`shares = amount × share_supply / total_assets`

Расчёты выполняются с использованием `u128`, а округление производится вниз в пользу Vault.

### Проверки безопасности

- Депозит не может быть равен нулю.
- Если расчёт даёт 0 Shares, операция отклоняется.
- Пользователь не может использовать чужую карточку.
- Для перевода токенов требуется подпись пользователя.
- Для выпуска Shares используется подпись PDA Vault.

## Проверка в Devnet

Для демонстрации были выполнены следующие операции:

| Операция | Баланс Vault после операции | Выпущено Shares | Транзакция |
|---|---:|---:|---|
| Admin вносит 1000 VLT | 1000 VLT | 1000 | [Открыть](https://explorer.solana.com/tx/2QY93wvPMqGvVLV5xpspwZKajikfcchxDriME29C6uGR54PQZguCuo23kkhDPoLuajyNGQpSRLYUE3wL1vToQ1PR?cluster=devnet) |
| Имитация дохода +100 VLT | 1100 VLT | 1000 | [Открыть](https://explorer.solana.com/tx/3VtHcynz4LsPCai3aV6ZX6kRTMGMAarQt9cNNKdMN4hZT78oDsd58NH56baFVskrtoXEc4Ko6Cteri1CoW1nbikZ?cluster=devnet) |
| User2 вносит 110 VLT | 1210 VLT | 1100 | [Открыть](https://explorer.solana.com/tx/5tsUc1DzPjZ6Fidupf58E7Cyem8MCYvda2ppUcav9y7Y5pbiw84ZtYukpYrDZHVGdzt9CbVAgLjinbzCBxrfLJJL?cluster=devnet) |

Дополнительная информация:
- User2 Wallet: `qf5zgB4p8GV1WGw1NmAxwnawNxoiecs4VseVui5RRPy`
- User2 Member PDA: `CKQxMVk3yZDjrM3NPNjspi6fV8P3dcxESgBz8jpZoz4H`
- [User2 Member в Explorer](https://explorer.solana.com/address/CKQxMVk3yZDjrM3NPNjspi6fV8P3dcxESgBz8jpZoz4H?cluster=devnet)

Доход в размере 100 VLT был имитирован прямым выпуском базового токена в хранилище. Это позволило проверить изменение стоимости одной доли перед внесением средств следующим пользователем.

## Результат недели

Реализован механизм Deposit и выпуска share-токенов. Проверено, что при увеличении стоимости активов Vault последующие вкладчики получают количество Shares пропорционально текущей стоимости хранилища.

---

# Week 10 — Реализация Withdraw и CPI

## Цель недели

Реализовать безопасный вывод токенов из Vault с учётом количества Shares пользователя и текущей стоимости его доли.

## Выполненная работа

1. Реализована инструкция `withdraw(shares)`.
2. Добавлен расчёт количества возвращаемых токенов.
3. Реализовано сжигание пользовательских Shares через Token Program CPI.
4. Настроен перевод токенов из Base Reserve пользователю.
5. Добавлено обновление состояния Vault и Member.
6. Реализованы проверки баланса и принадлежности аккаунтов.

## Логика Withdraw

При выполнении `withdraw(shares)` программа:

1. Получает количество Shares, которое пользователь хочет вывести.
2. Рассчитывает количество базовых токенов.
3. Выполняет Burn пользовательских Shares.
4. Переводит токены из хранилища Vault пользователю.
5. Обновляет данные Vault и Member.

### Формула вывода

`amount = shares × total_assets / share_supply`

Расчёт выполняется с округлением вниз.

### Использование CPI

В процессе вывода используются две операции Token Program:

- `Burn` — уничтожает share-токены пользователя.
- `TransferChecked` — переводит базовые токены из резерва Vault пользователю.

Пользователь подписывает операцию Burn собственным кошельком. Перевод токенов из хранилища подписывается программой через PDA Vault с использованием `invoke_signed`.

### Проверки безопасности

- Количество Shares должно быть больше нуля.
- Пользователь должен иметь достаточное количество Shares.
- Member PDA должен принадлежать соответствующему пользователю.
- Пользовательский Token Account должен быть корректным.
- Администратор не может напрямую переводить себе токены из Vault.

## Проверка в Devnet

| Операция | Получено пользователем | Баланс Vault / Shares после операции | Транзакция |
|---|---:|---:|---|
| User2 выводит 100 Shares | 110 VLT | 1100 VLT / 1000 Shares | [Открыть](https://explorer.solana.com/tx/2Y4KcYAY8X5mpak6abWUoembvg3baUrnr6n22LwyFisQ2gzBEWxgS5hBPjLGmm36RGwomSWUWnrWqr4AQVLAJD4S?cluster=devnet) |
| Admin выводит 500 Shares | 550 VLT | 550 VLT / 500 Shares | [Открыть](https://explorer.solana.com/tx/2sC2ui8czs6edd8JHtQ82xTisAbUyhQswPf9eZ9Du48uzxoMfpUcpDSrc7rT3EP8aRCSr7Edo3snfKPuUCKR61UV?cluster=devnet) |

### Проверка CPI в Solana Explorer

В транзакции вывода User2 можно увидеть следующие внутренние инструкции:

| Программа | Инструкция | Подписант |
|---|---|---|
| Token Program | `Burn` 100 Shares | User2 |
| Token Program | `TransferChecked` 110 VLT из Base Reserve | PDA Vault через `invoke_signed` |

Это подтверждает, что программа самостоятельно управляет резервом Vault, а администратор не может обойти установленную логику вывода.

## Результат недели

Реализован механизм Withdraw с использованием CPI. Пользователи могут выводить токены пропорционально своим Shares. Проверены Burn, перевод токенов через PDA и обновление состояния Vault.

---

# Week 11 — Создание Raydium CLMM Pool

## Цель недели

Изучить работу Automated Market Maker и Concentrated Liquidity Market Maker, подготовить пару токенов и создать CLMM-пул на Raydium Devnet.

## Выполненная работа

1. Подготовлен второй тестовый токен USDV.
2. Подготовлены балансы VLT и USDV для работы с пулом.
3. Настроено взаимодействие с Raydium SDK v2.
4. Подготовлена конфигурация Raydium CLMM для Devnet.
5. Создан пул ликвидности VLT/USDV.
6. Открыта ручная позиция поставщика ликвидности.
7. Проверены параметры цены, диапазона и ликвидности.

## Используемые токены

| Токен | Назначение | Mint Address | Explorer |
|---|---|---|---|
| VLT | Базовый токен Vault | `Ez3kVtFG4ToLLxPQJm7QAN9D56wk4q7jayJUVCgnxtDc` | [Открыть](https://explorer.solana.com/address/Ez3kVtFG4ToLLxPQJm7QAN9D56wk4q7jayJUVCgnxtDc?cluster=devnet) |
| USDV | Второй токен для CLMM | `8bg9NPpUArA1Ht1mBiDJBDcrbMFPDjGgu7kSaCthvfbR` | [Открыть](https://explorer.solana.com/address/8bg9NPpUArA1Ht1mBiDJBDcrbMFPDjGgu7kSaCthvfbR?cluster=devnet) |

## Параметры Raydium CLMM

| Параметр | Значение |
|---|---|
| Pool ID | `9b6FYTttgVJaVFmtwBztX9BdCJ8oreBjEF7hGyiWYkzi` |
| Raydium CLMM Program | `DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH` |
| AMM Config | `CD4aJtX11cqTCAc83nxSPkkh5JW2yjD6uwHeovjqQ1qu` |
| Mint A | USDV |
| Mint B | VLT |
| Tick Spacing | 60 |
| Trading Fee | 0.25% |
| Начальная цена | 1 VLT = 2 USDV |

**Ссылки:**
- [CLMM Pool в Solana Explorer](https://explorer.solana.com/address/9b6FYTttgVJaVFmtwBztX9BdCJ8oreBjEF7hGyiWYkzi?cluster=devnet)
- [Raydium CLMM Program](https://explorer.solana.com/address/DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH?cluster=devnet)
- [AMM Config](https://explorer.solana.com/address/CD4aJtX11cqTCAc83nxSPkkh5JW2yjD6uwHeovjqQ1qu?cluster=devnet)

## Token Vaults и дополнительные аккаунты пула

| Аккаунт | Адрес | Explorer |
|---|---|---|
| Pool Vault A | `5Jy1jpEHFYyrMLm6vBa4NbDNbLkH4TTNkArJoeqDsz4n` | [Открыть](https://explorer.solana.com/address/5Jy1jpEHFYyrMLm6vBa4NbDNbLkH4TTNkArJoeqDsz4n?cluster=devnet) |
| Pool Vault B | `ECEe5oJ6iMjPErEWQrpyL9r3bpnc2TJ86HJKwx3gdVZe` | [Открыть](https://explorer.solana.com/address/ECEe5oJ6iMjPErEWQrpyL9r3bpnc2TJ86HJKwx3gdVZe?cluster=devnet) |
| Observation | `C82uJAnnBkJfs1eM73YqQsq6kUn8BtCJmsnqkdSAuofu` | [Открыть](https://explorer.solana.com/address/C82uJAnnBkJfs1eM73YqQsq6kUn8BtCJmsnqkdSAuofu?cluster=devnet) |
| Tick Array Bitmap Extension | `H4KTYz6wB8M6ty5JkwWYLf2XRyamYqpdfBbV7h7M9P9N` | [Открыть](https://explorer.solana.com/address/H4KTYz6wB8M6ty5JkwWYLf2XRyamYqpdfBbV7h7M9P9N?cluster=devnet) |

## Создание пула и открытие позиции

Для создания пула использовался скрипт:

`scripts/04-create-pool.ts`

Взаимодействие с Raydium выполнялось через официальный Raydium SDK v2 с подключением к Devnet.

### Транзакции

| Операция | Signature | Solana Explorer |
|---|---|---|
| Выпуск тестовых токенов | `WxZjH9ExFjFtvJrJ5jhnVLAzgSTDGtrnbfDjoBJaEF9DXXDEkLB5XVRN9WcbsaZzgSsDNBCfWR3x8DfvEXEZ9MH` | [Открыть](https://explorer.solana.com/tx/WxZjH9ExFjFtvJrJ5jhnVLAzgSTDGtrnbfDjoBJaEF9DXXDEkLB5XVRN9WcbsaZzgSsDNBCfWR3x8DfvEXEZ9MH?cluster=devnet) |
| Создание CLMM Pool | `51cZtMLoMSsTc1R8pQMEULMcj2mH6YbMABjSsSK9gptJYDt67Pq4dC2DixaJX9QW6pTd6wWXU1cwu1bSKGwzzYWf` | [Открыть](https://explorer.solana.com/tx/51cZtMLoMSsTc1R8pQMEULMcj2mH6YbMABjSsSK9gptJYDt67Pq4dC2DixaJX9QW6pTd6wWXU1cwu1bSKGwzzYWf?cluster=devnet) |
| Открытие ручной позиции | `3KvsrzuHRhPnLJ7bAygRAR7Rgs2aLdkbXewuennfH6K1DLe2CFQqxkYRi8dNk6Fhc265yK5nDjoAvbpUmnErnLyp` | [Открыть](https://explorer.solana.com/tx/3KvsrzuHRhPnLJ7bAygRAR7Rgs2aLdkbXewuennfH6K1DLe2CFQqxkYRi8dNk6Fhc265yK5nDjoAvbpUmnErnLyp?cluster=devnet) |

### Параметры ручной позиции

| Параметр | Значение |
|---|---|
| Position NFT | `83cD6P7XXob6qXdHmSuRSUp2q8S78azLx6c33j8qziqv` |
| Tick Lower | -8040 |
| Tick Upper | -6000 |
| Нижняя цена | 1.822 USDV за VLT |
| Верхняя цена | 2.234 USDV за VLT |
| Внесено VLT | 2000 |
| Внесено USDV | 3378.15 |

[Position NFT в Solana Explorer](https://explorer.solana.com/address/83cD6P7XXob6qXdHmSuRSUp2q8S78azLx6c33j8qziqv?cluster=devnet)

## Что такое Concentrated Liquidity Market Maker

CLMM — модель автоматического маркет-мейкера, в которой поставщик ликвидности выбирает конкретный ценовой диапазон для размещения своих токенов.

В отличие от классического AMM, где ликвидность распределяется по всему диапазону цен, CLMM концентрирует её внутри выбранного интервала.

Основные понятия:

- **Pool** — пул обмена двух токенов.
- **Tick** — ценовая отметка, используемая для определения диапазона.
- **Tick Spacing** — минимальный шаг между допустимыми ценовыми отметками.
- **Position** — позиция поставщика ликвидности с выбранным ценовым диапазоном.
- **Liquidity** — объём ликвидности, размещённой в пуле.

### Почему выбран такой диапазон

Для тестовой пары был выбран диапазон от 1.822 до 2.234 USDV за VLT. Это позволило разместить ликвидность вокруг начальной цены и подготовить пул для дальнейших тестов обмена и получения комиссий.

Из-за `tickSpacing = 60` границы диапазона должны соответствовать допустимым значениям тиков.

## Результат недели

Создан Raydium CLMM Pool для пары VLT/USDV. Подготовлены и проверены токены, конфигурация пула, адреса Token Vault и Observation. Открыта ручная позиция ликвидности с заданным ценовым диапазоном.

Подготовлена инфраструктура для дальнейшей интеграции Raydium CLMM со смарт-контрактом Liquidity Vault.

---

# Итог Weeks 8–11

За четыре недели была последовательно реализована основа проекта Liquidity Vault:

| Неделя | Основной результат |
|---|---|
| Week 8 | Создание и развёртывание базовой Anchor-программы, Vault PDA и Member PDA |
| Week 9 | Реализация Deposit, расчёта Shares и выпуска share-токенов |
| Week 10 | Реализация Withdraw, Burn и Token Transfer через CPI |
| Week 11 | Создание Raydium CLMM Pool VLT/USDV и открытие ручной позиции ликвидности |

В результате был создан базовый механизм пользовательских депозитов и вывода средств, а также подготовлена инфраструктура Raydium CLMM для дальнейшего управления ликвидностью через Vault.
