# otus-dapps-examples

Практические примеры к занятиям 24–27 курса Otus **«DApps-Development»**: четыре небольших, но законченных смарт-контракта на Rust для Solana и NEAR.

Каждое занятие ведёт от модели платформы к коду, автоматическим тестам и самостоятельному деплою в devnet/testnet. Во всех каталогах есть русский README с инструкциями, инвариантами, заданием и типовыми ошибками.

## Занятия

| № | Тема | Практический результат | Код |
|---|---|---|---|
| 24 | Solana: accounts, authority, Anchor | Счётчик, который изменяет только назначенный владелец | [`solana/24-counter-program/`](solana/24-counter-program/) |
| 25 | Solana: PDA, seeds, CPI, close | Доска сообщений с редактированием, tips и удалением | [`solana/25-pda-message-board/`](solana/25-pda-message-board/) |
| 26 | NEAR: account model, state, view/call | Изолированные статусы пользователей на `LookupMap` | [`near/26-status-contract/`](near/26-status-contract/) |
| 27 | NEAR: deposits, promises, balances | Пожертвования с накоплением сумм и переводом beneficiary | [`near/27-donation-contract/`](near/27-donation-contract/) |

Рекомендуемый порядок — последовательный. Занятие 25 использует accounts и Anchor из занятия 24; занятие 27 опирается на состояние, окружение и sandbox из занятия 26.

## Что проверяется автоматически

**Solana:** настоящая SBF-сборка программы и LiteSVM-транзакции. Тесты проверяют не только возвращаемую ошибку, но и состояние, PDA, балансы и закрытие account. Отдельные клиенты собирают те же instructions для devnet.

**NEAR:** unit-тесты эмулируют VM context; sandbox-тесты собирают WASM, запускают локальную ноду, создают accounts, выполняют deploy и настоящие вызовы. В donation-тесте дополнительно сверяется баланс beneficiary.

Базовые команды внутри каждого занятия:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

Далее используйте README конкретного занятия: Solana требует `cargo build-sbf` перед `cargo test`, NEAR — `cargo near build non-reproducible-wasm` и отдельный sandbox-тест.

## Подготовка инструментов

- Rust с поддержкой edition 2024, `rustfmt` и `clippy`;
- Solana CLI и Anchor CLI — <https://www.anchor-lang.com/docs/installation>;
- `cargo-near`, `wasm32-unknown-unknown`, NEAR CLI — <https://docs.near.org/tools/sdk> и <https://docs.near.org/tools/near-cli>.

В манифестах указаны минимальные и проверенные версии. `Cargo.lock` намеренно не публикуется: это учебные примеры, а не воспроизводимый релиз с зафиксированным dependency graph. При существенных обновлениях зависимостей повторяйте весь набор тестов.

## Сетевые операции и безопасность

Все сценарии рассчитаны на **LiteSVM, NEAR Sandbox, Solana devnet и NEAR testnet**. Реальный деплой не считается выполненным, пока CLI не вернул успешный результат и транзакция не проверена.

- Не публикуйте private keys, seed phrases, wallet keypairs, `.env` и локальные credentials.
- Храните ключи вне репозитория; не используйте учебные devnet/testnet-ключи для mainnet.
- Не перезаписывайте существующий `~/.config/solana/id.json` и NEAR keychain.
- Публичный `declare_id!` в Solana-примере не означает наличие соответствующего приватного program keypair: для своего деплоя используйте `anchor keys sync`, как описано в README.
- Не выполняйте mainnet-операции на материалах этих занятий.

## Структура репозитория

```text
solana/
├── 24-counter-program/
└── 25-pda-message-board/
near/
├── 26-status-contract/
└── 27-donation-contract/
```

Сгенерированные `target`, SBF/WASM/ABI, lock-файлы, ключи и локальные настройки исключены через `.gitignore`.
