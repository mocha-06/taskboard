# Taskboard

Laravel Rust で作った、個人開発向けのかんばんボードです。タスクを「未着手」「進行中」「完了」で整理し、期限切れや全体の進捗を一画面で確認できます。

![サンプルのタスクが入った Taskboard の画面](docs/taskboard.png)

## できること

- タスクを作成・編集・削除し、カードから着手・完了・再開する
- 説明、3段階の優先度、任意の期限を設定する
- タスク名・説明で検索し、優先度・期限切れ・完了済みで絞り込む
- サイドバーの「タグ」の＋ボタンでタグを作り、タスク画面で複数付ける。サイドバーの選択欄やカードのタグから表示を切り替える
- 完了率と件数を確認する。期限切れは日本時間の日付を基準に判定する

## ローカルで起動する

Rust 1.99 以上と Node.js 24.11 以上の 24 系を使用します。SQLite のデータファイルは初回のマイグレーションで `storage/app/taskboard.sqlite` に作成されます。

```bash
npm ci
npm run build
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed demo
cargo run -- serve --host 127.0.0.1 --port 8000
```

[http://127.0.0.1:8000](http://127.0.0.1:8000) を開きます。`db:seed demo` は任意です。空のデータベースに、各列の状態と期限切れの表示を試せるサンプルを8件追加します。個人のローカル利用を想定しています。

既存のデータベースにタグ機能を追加する場合は、プロジェクトのフォルダで `cargo run -- migrate` を実行します。

## 開発モードで起動する

環境設定とマイグレーションを済ませたら、Node.js 24.11 以上の 24 系を有効にして実行します。

```bash
node -v
laravel --version
laravel dev
```

Laravel CLI が `package.json` の開発スクリプトを実行し、Rust サーバーと Vite を起動します。[http://localhost:8000](http://localhost:8000) を開きます。Laravel CLI の導入前でも `npm run dev` で同じ開発スクリプトを実行できます。

## 実装のポイント

- **Laravel Rust + SQLite**。Rust の列挙型で状態と優先度を表現し、期限はカレンダーの日付型で保存します。入力検証を通過したフィールドをモデルに反映します。 [ハンドラー](src/http/handlers/tasks.rs) · [データモデル](src/models/task.rs)
- **Inertia + React + TypeScript**。Rust のルートがタスク一覧を React のページに渡します。フォームは Inertia で送信し、検索と絞り込みは取得した一覧から即時に反映します。 [ボード画面](resources/js/pages/Tasks/Index.tsx)
- **部分更新**。カードから状態を変更すると、状態だけを `PATCH` します。編集画面から期限を空にすると、保存済みの期限を解除できます。 [HTTP テスト](tests/tasks.rs)

## テスト

```bash
cargo test
cargo fmt --check
npm run types:check
npm run build
```

## ライセンス

Laravel Rust スターターの [MIT ライセンス](LICENSE.md) を同梱しています。
