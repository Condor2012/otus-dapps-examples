# Занятие 25. Solana: PDA-доска сообщений и CPI

Развиваем счётчик до небольшого приложения: каждый автор создаёт адресуемые сообщения, редактирует и удаляет их, а другие пользователи отправляют автору tips в lamports.

## Что осваиваем

- deterministic address через `Pubkey::find_program_address`;
- seeds, canonical bump и хранение bump в состоянии;
- `init` для PDA и `close` для возврата lamports автору;
- `has_one`, `seeds` и `bump` как части авторизации;
- проверку произвольного account перед его использованием;
- CPI в System Program через `system_program::transfer`;
- атомарность: ошибка отменяет и перевод, и изменение счётчика tips;
- LiteSVM-сценарии с реальными балансами и закрытием account.

## Модель данных

PDA сообщения вычисляется из трёх seeds:

```text
"message" | author Pubkey | message_id как little-endian u64
```

Поэтому один автор может создать много сообщений с разными `message_id`, а адрес заранее вычисляется клиентом без хранения реестра.

`Message` содержит `author`, `message_id`, `text`, `tips` и `bump`. Текст ограничен 140 UTF-8 bytes; `String` учитывается как 4-byte length prefix плюс максимальный буфер. `Message::SPACE` также включает 8-byte Anchor discriminator.

## Инварианты

1. PDA должен соответствовать автору, `message_id` и сохранённому bump.
2. Пустой и слишком длинный текст отклоняется.
3. Редактировать и закрывать сообщение может только автор.
4. Получатель tip должен совпадать с `message.author`.
5. Нулевой tip запрещён, сумма tips увеличивается через `checked_add`.
6. `close_message` удаляет account и возвращает его lamports автору.

## Структура

```text
25-pda-message-board/
├── Anchor.toml
├── Cargo.toml
├── src/lib.rs           # create/edit/tip/close, PDA constraints и CPI
├── tests/board.rs       # полный жизненный цикл и негативные случаи
└── client/              # независимый devnet client
    ├── Cargo.toml
    └── src/main.rs
```

## Подготовка и локальная проверка

Ориентиры: Solana CLI 4.4.2, Anchor 1.2.2, Rust с edition 2024. Установка описана в <https://www.anchor-lang.com/docs/installation> и в README занятия 24.

```bash
cargo fmt --all -- --check
cargo build-sbf
cargo test
cargo clippy --all-targets -- -D warnings
cargo check --manifest-path client/Cargo.toml
```

Тесты используют `target/deploy/pda_message_board.so`. Они проверяют canonical bump, редактирование, перевод 250 000 lamports, счётчик tips, закрытие PDA, чужого автора, невалидный текст и неправильного получателя без перевода.

## Деплой в devnet

Как и в занятии 24, опубликуйте собственный Program ID, а не пытайтесь найти приватный ключ учебного `declare_id!`:

```bash
anchor build
anchor keys sync
anchor build

solana config set -ud
solana airdrop 2
anchor deploy
```

Кошелёк по умолчанию находится в `~/.config/solana/id.json`, вне репозитория. Не перезаписывайте существующий ключ и не выполняйте эти команды для mainnet.

## Вызовы через Rust client

Создание сообщения автора с `MESSAGE_ID=7`:

```bash
TEXT='hello devnet' MESSAGE_ID=7 \
  cargo run --manifest-path client/Cargo.toml -- create
```

Редактирование тем же автором:

```bash
TEXT='updated from Rust' MESSAGE_ID=7 \
  cargo run --manifest-path client/Cargo.toml -- edit
```

Tip своему сообщению для проверки механики:

```bash
MESSAGE_ID=7 LAMPORTS=1000 \
  cargo run --manifest-path client/Cargo.toml -- tip
```

Чтобы отправить tip чужому сообщению, запустите client с ключом другого devnet-пользователя и передайте публичный адрес автора:

```bash
export SOLANA_KEYPAIR="/safe/path/outside/repository/tipper.json"
export AUTHOR_PUBKEY="ПУБЛИЧНЫЙ_АДРЕС_АВТОРА"
MESSAGE_ID=7 LAMPORTS=1000 \
  cargo run --manifest-path client/Cargo.toml -- tip
```

Удаление сообщения его автором:

```bash
unset AUTHOR_PUBKEY
MESSAGE_ID=7 cargo run --manifest-path client/Cargo.toml -- close
```

По умолчанию используются `~/.config/solana/id.json`, `https://api.devnet.solana.com`, `MESSAGE_ID=7`, текст `hello devnet` и 1000 lamports. Клиент печатает PDA и Explorer URL.

## Самостоятельная работа

Добавьте `like` без перевода средств: PDA `["like", message, user]` должен гарантировать один like от пользователя на сообщение.

Критерии выполнения:

1. Повторный like того же пользователя отклоняется через уже существующий PDA.
2. В `Message` хранится `likes: u64`, увеличение выполняется через `checked_add`.
3. Нельзя подменить message или user при вычислении seeds.
4. Тесты покрывают два разных пользователя, повторный like и чужой PDA.
5. Добавлена client-команда и сохранены все прежние проверки.

Дополнительное задание: ограничьте возможность автора отправлять tip самому себе отдельной ошибкой и проверьте неизменность баланса.

## Типовые ошибки

- **PDA подписывает create как Keypair.** PDA не имеет приватного ключа; создание выполняет программа по seeds.
- **Проверяется только подпись автора.** Нужны ещё `has_one` и seeds, связывающие подписанта с конкретным состоянием.
- **Recipient объявлен `UncheckedAccount` без проверки.** В примере он обязательно сравнивается с `message.author` до CPI.
- **Счётчик tips увеличен до перевода.** Сначала выполняется CPI, затем checked update; при любой ошибке вся транзакция откатывается.
- **Длина текста измерена символами.** Здесь лимит задан в UTF-8 bytes через `text.len()`, что соответствует расчёту space.

## Материалы

- PDA: <https://solana.com/docs/core/pda>
- CPI: <https://solana.com/docs/core/cpi>
- Транзакции: <https://solana.com/docs/core/transactions>
- Anchor constraints: <https://www.anchor-lang.com/docs/references/account-constraints>
