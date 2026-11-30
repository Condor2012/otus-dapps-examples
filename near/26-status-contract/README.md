# Занятие 26. NEAR: персональные статусы

Первый NEAR-контракт на современном `near-sdk`: каждый пользователь сохраняет один статус, читает статусы других и удаляет только свой.

## Что осваиваем

- NEAR account как контейнер кода, состояния, баланса и ключей;
- разницу между `current_account_id`, `predecessor_account_id` и `signer_account_id`;
- `#[near(contract_state)]`, `#[near]`, `#[init]` и `PanicOnDefault`;
- Borsh для состояния и JSON для публичных аргументов/результатов;
- ленивую коллекцию `LookupMap` с уникальным prefix;
- view- и call-вызовы;
- unit-тесты с `VMContextBuilder` и интеграционный тест в NEAR Sandbox;
- сборку WASM и деплой в testnet.

## Модель и инварианты

Ключом `LookupMap<AccountId, String>` служит `env::predecessor_account_id()`. Пользователь не передаёт автора через JSON и не может записать статус за другого.

1. До `new` состояние не считается инициализированным: `PanicOnDefault` запрещает случайный пустой default.
2. Статус не может быть пустым или состоять только из пробелов.
3. Максимальная длина — 140 UTF-8 bytes.
4. Пользователь изменяет и удаляет только запись со своим predecessor.
5. `get_status` не меняет состояние и возвращает `Option<String>`.

В прямом вызове пользователя predecessor и signer обычно совпадают. При cross-contract call predecessor станет промежуточным контрактом, поэтому выбор account из окружения является частью интерфейса и авторизации.

## Структура

```text
26-status-contract/
├── Cargo.toml
├── rust-toolchain.toml  # stable, rustfmt, clippy, wasm32-unknown-unknown
├── src/lib.rs           # контракт и четыре unit-теста
└── tests/sandbox.rs     # сборка WASM, deploy и вызовы в локальной ноде
```

## Установка

Нужны Rust с поддержкой edition 2024, `cargo-near` и NEAR CLI для testnet. Минимальная версия Rust указана в `Cargo.toml`; файл `rust-toolchain.toml` автоматически добавляет target и компоненты.

```bash
cargo install cargo-near --locked
cargo install near-cli-rs --locked
rustup target add wasm32-unknown-unknown
cargo near --version
near --version
```

Документация: <https://docs.near.org/tools/sdk> и <https://docs.near.org/tools/near-cli>.

## Проверка

```bash
cargo fmt --all -- --check
cargo test --lib
cargo near build non-reproducible-wasm
cargo test --test sandbox -- --nocapture
cargo clippy --all-targets -- -D warnings
```

Sandbox-тест сам собирает контракт через `cargo-near-build`, скачивает pinned near-sandbox binary при первом запуске, создаёт Alice, Bob и contract account, разворачивает WASM с `new`, выполняет оба `set_status`, читает значения и удаляет статус Alice. Публичная сеть и тестовые NEAR не нужны.

Первый запуск может занять время из-за загрузки ноды. Если бинарник уже установлен отдельно, можно задать `NEAR_SANDBOX_BIN_PATH=/absolute/path/to/near-sandbox`.

## Деплой в testnet

Используйте новый тестовый аккаунт. Ниже `status.YOUR_NAME.testnet` и `alice.YOUR_NAME.testnet` — placeholder-значения: замените их на свои уникальные Account ID.

Пример создания аккаунта через faucet, если сервис доступен:

```bash
near account create-account sponsor-by-faucet-service status.YOUR_NAME.testnet \
  autogenerate-new-keypair save-to-keychain network-config testnet create
```

Аккаунт также можно создать через testnet wallet и затем импортировать ключ в NEAR CLI. Не помещайте credentials в каталог репозитория.

Сборка и деплой с инициализацией:

```bash
cargo near build non-reproducible-wasm

near contract deploy status.YOUR_NAME.testnet \
  use-file target/near/status_contract.wasm \
  with-init-call new json-args '{}' \
  prepaid-gas '100 Tgas' attached-deposit '0 NEAR' \
  network-config testnet sign-with-keychain send
```

`new` вызывается один раз на новом состоянии. Для повторного сценария с чистого листа используйте новый contract account; повторный deploy с init на уже инициализированный контракт не является reset.

## Вызовы

Создайте или импортируйте тестового пользователя, затем установите статус:

```bash
near contract call-function as-transaction status.YOUR_NAME.testnet set_status \
  json-args '{"message":"Изучаю NEAR"}' \
  prepaid-gas '30 Tgas' attached-deposit '0 NEAR' \
  sign-as alice.YOUR_NAME.testnet network-config testnet sign-with-keychain send
```

Прочитайте статус:

```bash
near contract call-function as-read-only status.YOUR_NAME.testnet get_status \
  json-args '{"account_id":"alice.YOUR_NAME.testnet"}' \
  network-config testnet now
```

Удалите свой статус:

```bash
near contract call-function as-transaction status.YOUR_NAME.testnet delete_status \
  json-args '{}' prepaid-gas '30 Tgas' attached-deposit '0 NEAR' \
  sign-as alice.YOUR_NAME.testnet network-config testnet sign-with-keychain send
```

Проверьте результат фактическим вызовом `get_status`: должно вернуться `null`.

## Самостоятельная работа

Добавьте историю статусов: `LookupMap<AccountId, Vec<String>>`, метод `status_history` и лимит истории в пять записей.

Критерии выполнения:

1. Текущий статус и история не позволяют выбрать чужого автора через аргументы.
2. При шестой записи удаляется самая старая, текущий статус остаётся последним.
3. Unit-тесты проверяют двух пользователей и границу лимита.
4. Sandbox-тест читает историю после нескольких транзакций.
5. README содержит команды для нового метода; все проверки проходят.

Дополнительно: сравните `Vec` внутри значения с отдельной коллекцией и объясните стоимость чтения/записи всей истории.

## Типовые ошибки

- **Автор передаётся аргументом `account_id`.** Для записи используйте predecessor, а не пользовательский JSON.
- **`LookupMap::new` вызывается при каждом методе.** Prefix создаётся при инициализации состояния, а не как замена хранилищу.
- **Одинаковые prefix у разных коллекций.** Это приводит к конфликту ключей storage.
- **WASM собран обычным host-target.** Нужен `wasm32-unknown-unknown`; удобнее использовать `cargo near build`.
- **Sandbox принят за testnet.** Sandbox — отдельная локальная нода; её accounts и состояние не существуют в публичной сети.

## Материалы

- Окружение контракта: <https://docs.near.org/smart-contracts/anatomy/environment>
- Коллекции: <https://docs.near.org/smart-contracts/anatomy/collections>
- Sandbox testing: <https://docs.near.org/smart-contracts/testing/integration-test>
- near-sdk-rs: <https://github.com/near/near-sdk-rs>
