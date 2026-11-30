# Занятие 27. NEAR: пожертвования и Promise::transfer

Второй NEAR-контракт принимает NEAR от пользователей, накапливает сумму по каждому donor и перечисляет пожертвование beneficiary.

## Что осваиваем

- `attached_deposit` и `#[payable]`;
- `NearToken`, yoctoNEAR и checked arithmetic;
- JSON-типы `U128` и `U64` для значений вне безопасного диапазона JavaScript number;
- `IterableMap` для хранения и пагинированного перечисления;
- `Promise::transfer` и асинхронную модель receipts;
- разницу между состоянием контракта и фактическим балансом аккаунта;
- unit- и sandbox-проверки денежных сценариев;
- testnet-вызовы с attached deposit.

## Инварианты

1. Контракт инициализируется конкретным `beneficiary`.
2. `donate` принимает только положительный deposit.
3. Повторные переводы одного donor суммируются через `checked_add`.
4. Каждая успешная операция создаёт transfer promise на весь deposit beneficiary.
5. Контракт не оставляет donation на собственном балансе как накопление.
6. Список donors поддерживает `from_index`/`limit`, а `limit` ограничен 50.

Важно: `Promise` — запланированное действие, а не синхронное изменение чужого баланса внутри функции. В production-контрактах нужно отдельно проектировать поведение при неуспешном receipt и не считать возврат `Promise` доказательством окончательного исполнения всего сценария.

## Структура

```text
27-donation-contract/
├── Cargo.toml
├── rust-toolchain.toml
├── src/lib.rs           # donate, views, пагинация и unit-тесты
└── tests/sandbox.rs     # реальные депозиты, state и баланс beneficiary
```

## Установка и локальная проверка

Установка совпадает с занятием 26: Rust, `cargo-near`, `near-cli-rs`, target `wasm32-unknown-unknown`.

```bash
cargo fmt --all -- --check
cargo test --lib
cargo near build non-reproducible-wasm
cargo test --test sandbox -- --nocapture
cargo clippy --all-targets -- -D warnings
```

Sandbox-тест создаёт Alice, Bob, beneficiary и contract, затем выполняет deposits 1 NEAR, 1 NEAR и ещё 3 NEAR от Alice. Проверяются два donors, итог Alice 4 NEAR, две записи и увеличение фактического баланса beneficiary ровно на 5 NEAR в используемой версии протокола.

Не переносите в тесты жёстко заданную «storage cost» из старых примеров: фиксируйте начальный и конечный балансы и проверяйте поведение на актуальной ноде. Первый sandbox-запуск может скачивать бинарник; при необходимости используйте `NEAR_SANDBOX_BIN_PATH`.

## Деплой в testnet

Замените все placeholder Account ID на свои. Для контракта нужен новый аккаунт, для beneficiary — существующий тестовый аккаунт получателя.

```bash
cargo near build non-reproducible-wasm

near contract deploy donation.YOUR_NAME.testnet \
  use-file target/near/donation_contract.wasm \
  with-init-call new \
  json-args '{"beneficiary":"beneficiary.YOUR_NAME.testnet"}' \
  prepaid-gas '100 Tgas' attached-deposit '0 NEAR' \
  network-config testnet sign-with-keychain send
```

Если аккаунт создаётся через доступный faucet:

```bash
near account create-account sponsor-by-faucet-service donation.YOUR_NAME.testnet \
  autogenerate-new-keypair save-to-keychain network-config testnet create
```

Ключи и keychain должны оставаться вне репозитория. Повторная инициализация не заменяет beneficiary и не очищает donations; для нового независимого эксперимента создайте новый contract account.

## Вызовы

Пожертвование 0.1 NEAR от Alice:

```bash
near contract call-function as-transaction donation.YOUR_NAME.testnet donate \
  json-args '{}' prepaid-gas '30 Tgas' attached-deposit '0.1 NEAR' \
  sign-as alice.YOUR_NAME.testnet network-config testnet sign-with-keychain send
```

Проверка beneficiary и числа donors:

```bash
near contract call-function as-read-only donation.YOUR_NAME.testnet beneficiary \
  json-args '{}' network-config testnet now

near contract call-function as-read-only donation.YOUR_NAME.testnet number_of_donors \
  json-args '{}' network-config testnet now
```

Сумма Alice и страница списка:

```bash
near contract call-function as-read-only donation.YOUR_NAME.testnet \
  get_donation_for_account \
  json-args '{"account_id":"alice.YOUR_NAME.testnet"}' \
  network-config testnet now

near contract call-function as-read-only donation.YOUR_NAME.testnet get_donations \
  json-args '{"from_index":0,"limit":20}' network-config testnet now
```

`total_amount` возвращается строкой в yoctoNEAR через `U128`. Дополнительно сравните баланс beneficiary до и после вызова через `near account view-account-summary`.

## Самостоятельная работа

Добавьте цель сбора `goal: NearToken` и view `funding_progress`, который возвращает общую сумму, цель и признак достижения.

Критерии выполнения:

1. Цель задаётся в `new` и больше нуля.
2. Общая сумма вычисляется без переполнения; не добавляйте неограниченный публичный метод изменения цели.
3. JSON не использует числовой литерал для `u128`.
4. Unit-тесты покрывают сумму ниже цели, равную цели и выше цели.
5. Sandbox проверяет прогресс после нескольких deposits.

Дополнительное задание: спроектируйте отказоустойчивый вариант, который не пересылает деньги сразу, а позволяет beneficiary вызвать отдельный `withdraw`. Объясните, какие проверки баланса и защита от повторного withdraw тогда понадобятся.

## Типовые ошибки

- **Метод без `#[payable]` вызывается с deposit.** Такой вызов должен отклоняться; признак payable здесь включён намеренно.
- **Сумма берётся из JSON.** Деньги приходят через `env::attached_deposit()`, а не через доверенный аргумент пользователя.
- **`u128` сериализуется как обычный JSON number.** Используйте `U128`, чтобы не потерять точность в клиентах.
- **Возврат `Promise` считается готовым переводом.** Receipt исполняется асинхронно; sandbox-тест проверяет фактический итог.
- **`get_donations` возвращает всю коллекцию.** Без пагинации большой state приведёт к чрезмерному gas и размеру ответа.
- **Учебный ключ используется на mainnet.** Пример рассчитан только на sandbox/testnet.

## Материалы

- Cross-contract calls и promises: <https://docs.near.org/smart-contracts/anatomy/cross-contract>
- Окружение и deposit: <https://docs.near.org/smart-contracts/anatomy/environment>
- Коллекции: <https://docs.near.org/smart-contracts/anatomy/collections>
- Sandbox testing: <https://docs.near.org/smart-contracts/testing/integration-test>
