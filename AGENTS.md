# Repository Guidelines

## Project Structure & Module Organization
- ルートは Rust ワークスペース。`common/` は共有ユーティリティ、`domain/` はドメインモデル、`store/` は永続化レイヤーと `store/migrations`・`store/sql` の SQLx マイグレーションを保持。`webapp/` は Salvo ベースの Web サーバーで、エントリーポイントは `webapp/src/bin/server.rs`、機能別モジュールは `webapp/src/features` 配下。静的アセットは `webapp/static` に配置。
- コンテナ関連は `docker/`、補助スクリプトは `scripts/`、ルート `justfile` でよく使うタスクをまとめています。生成物は `target/` に出力されるためコミットしないでください。

## Build, Test, and Development Commands
- `cargo +nightly fmt` でワークスペース全体を整形（CI と同一設定）。
- `cargo clippy --all-targets --all-features` で推奨警告を解消するまで lint を実行。
- `cargo test` で全クレートのユニット/統合テストを実行。対象を絞る場合は `-p <crate>` を付与。
- アプリ実行は `cargo run -p webapp --bin server`。環境変数（例: `DATABASE_URL`、Redis 接続情報）を事前に設定してください。
- マイグレーションは `just migrate up` または `./scripts/sqlx-migrate.sh up`。ロールバックは `... down` を使用。

## Coding Style & Naming Conventions
- Rust は rustfmt デフォルト（4 スペース、100 列目以内を意識）。`snake_case` で変数/関数、`CamelCase` で型・トレイト、`SCREAMING_SNAKE_CASE` で定数を命名。
- クレート境界の責務を明確に: ドメインロジックは `domain`、永続化は `store`、外部 I/O と HTTP は `webapp` に集約。共有定義は `common` に配置。
- ログは `tracing` を使用し、失敗時は `eyre`/`color-eyre` でコンテキストを付与。

## Testing Guidelines
- 単体テストは各モジュール内に `mod tests` を設け、ケース名は「振る舞い_期待値」の形で明示。統合テストは `tests/` ディレクトリを用意してシナリオ単位で記述。
- クリティカルパス（認証、入出金計算、永続化エラー処理など）は回帰を防ぐため最優先でカバー。必要に応じてテスト用の軽量フィクスチャを `common` に追加。

## Commit & Pull Request Guidelines
- コミットメッセージは Conventional Commits（例: `feat: add auth session middleware`, `fix: handle invalid token`）で要約を簡潔に。意味のある最小単位で分割し、lint/test が通ることを確認してから共有してください。
- PR では背景、主な変更点、実行したテスト結果を箇条書きで記載し、関連 Issue があれば `Refs #<番号>` を添付。UI 変更やレスポンス形式の更新時はスクリーンショットまたはサンプルレスポンスを添えるとレビューが円滑です。

## Migrations & Environment Tips
- `store/migrations` のバージョン管理を厳守し、手動で DB 状態を変更しないこと。新規クエリは `store/sql` に整理し、SQLx のオフラインモード用にスキーマを最新化してください。
- 環境変数は `.envrc` などシェルの仕組みで注入し、シークレットをリポジトリに含めないでください。ローカルと本番で設定差分を意識し、`config` モジュール等で明示的にロードするようにします。
