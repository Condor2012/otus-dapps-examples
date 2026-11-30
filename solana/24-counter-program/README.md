# Занятие 24. Solana: счётчик с authority

Первая Solana-программа на Anchor. Студент создаёт отдельный account для состояния, сохраняет в нём счётчик и владельца, а затем разрешает увеличивать значение только владельцу.

## Что осваиваем

- чем program account отличается от account с данными;
- как Anchor описывает входные accounts через `#[derive(Accounts)]`;
- зачем нужны `Signer`, `Account<T>` и `Program<System>`;
- как `init` создаёт состояние и оплачивает rent-exempt reserve;
- как `mut`, `has_one` и подпись authority ограничивают изменение состояния;
- как тестировать настоящий SBF-бинарник в LiteSVM без сети;
- как собрать instruction и отправить транзакцию в devnet.

## Инварианты

1. `initialize` создаёт новый counter и записывает `count = 0`.
2. Подписавший инициализацию payer становится `authority`.
3. `increment` принимает только подпись сохранённого authority.
4. Значение увеличивается через `checked_add`; переполнение возвращает ошибку.
5. Ошибочная транзакция не меняет состояние.

Программа намеренно небольшая: здесь важны модель accounts и проверки доступа, а не бизнес-логика.

## Структура

```text
24-counter-program/
├── Anchor.toml          # версии инструментов и devnet Program ID
├── Cargo.toml           # программа и LiteSVM-зависимости
├── src/lib.rs           # состояние, instructions, constraints, ошибка
├── tests/counter.rs     # позитивный и негативный сценарии
└── client/              # независимый devnet client
    ├── Cargo.toml
    └── src/main.rs
```

Клиент вынесен в отдельный crate: его RPC-зависимости не должны менять согласованный граф версий, необходимый LiteSVM.

## Подготовка

Нужны Rust, Solana CLI и Anchor CLI. Ориентиры этой версии: Rust с поддержкой edition 2024, Solana CLI 4.4.2, Anchor 1.2.2. Официальная установка: <https://www.anchor-lang.com/docs/installation>.

```bash
rustup component add rustfmt clippy
anchor --version
solana --version
cargo build-sbf --version
```

## Сборка и проверка

Все команды запускаются из каталога занятия:

```bash
cargo fmt --all -- --check
cargo build-sbf
cargo test
cargo clippy --all-targets -- -D warnings
cargo check --manifest-path client/Cargo.toml
```

Тесты загружают `target/deploy/counter_program.so`, поэтому `cargo build-sbf` обязателен перед `cargo test`. Сеть и SOL для LiteSVM не нужны.

Проверяются:

- инициализация и увеличение счётчика;
- отказ чужому authority;
- неизменность `count` и `authority` после отклонённой транзакции.

## Деплой в devnet

Репозиторий содержит учебный `declare_id!`, но не содержит его приватный program keypair. Поэтому перед первым своим деплоем нужно создать собственный Program ID и синхронизировать исходники:

```bash
anchor build
anchor keys sync
anchor build
```

`anchor keys sync` изменит Program ID в `src/lib.rs` и `Anchor.toml`. Для общего класса преподаватель может заранее выполнить эти команды и раздать студентам только публичный ID.

Настройте отдельный devnet-кошелёк вне репозитория:

```bash
solana config set -ud
solana-keygen new --outfile ~/.config/solana/id.json
solana airdrop 2
solana balance
anchor deploy
```

Не перезаписывайте существующий кошелёк. Если `id.json` уже есть, пропустите генерацию. При rate limit используйте официальный web faucet. Airdrop и deploy — сетевые операции: успешность проверяйте по фактическому ответу CLI и Explorer, а не по отсутствию ошибки в инструкции.

## Вызовы через Rust client

Создайте отдельный keypair для account состояния один раз:

```bash
solana-keygen new --outfile ~/.config/solana/counter.json
```

Затем:

```bash
cargo run --manifest-path client/Cargo.toml -- initialize
cargo run --manifest-path client/Cargo.toml -- increment
cargo run --manifest-path client/Cargo.toml -- increment
```

Клиент печатает адрес counter и ссылку на транзакцию в Solana Explorer. Можно задать пути и RPC явно:

```bash
export SOLANA_KEYPAIR="$HOME/.config/solana/id.json"
export COUNTER_KEYPAIR="$HOME/.config/solana/counter.json"
export SOLANA_RPC_URL="https://api.devnet.solana.com"
```

Повторный `initialize` с тем же counter должен завершиться ошибкой: account уже существует.

## Самостоятельная работа

Добавьте `decrement` с защитой от underflow и собственной ошибкой `Underflow`.

Критерии выполнения:

1. Уменьшать счётчик может только authority.
2. При `count = 0` возвращается `Underflow`.
3. LiteSVM-тест проверяет и ошибку, и неизменность состояния.
4. В client добавлена команда `decrement`.
5. Форматирование, тесты и строгий Clippy проходят.

Дополнительно: добавьте `set_count(value: u64)` и объясните, почему наличия подписи недостаточно без `has_one = authority`.

## Типовые ошибки

- **Программа и состояние записаны в один Pubkey.** Это разные accounts: исполняемый program account хранит код, counter account хранит данные.
- **Не подписан counter при initialize.** Здесь создаётся keypair-backed account, поэтому его подпись входит в транзакцию вместе с payer.
- **Запущен `cargo test` без SBF-сборки.** Тест читает реальный `.so`; сначала выполните `cargo build-sbf`.
- **После `anchor keys sync` используется старый ID.** Пересоберите программу и client.
- **Ключи помещены в каталог проекта.** Так делать нельзя: храните devnet keypairs вне репозитория и никогда не используйте учебные ключи для mainnet.

## Материалы

- Solana accounts: <https://solana.com/docs/core/accounts>
- Solana instructions: <https://solana.com/docs/core/instructions>
- Anchor accounts: <https://www.anchor-lang.com/docs/basics/accounts>
- Account constraints: <https://www.anchor-lang.com/docs/references/account-constraints>
