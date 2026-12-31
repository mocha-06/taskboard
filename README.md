# Taskboard

Laravel Rust で作った、個人開発向けのかんばんボードです。タスクを「未着手」「進行中」「完了」で整理し、期限切れや全体の進捗を一画面で確認できます。

[公開デモを開く](https://mocha-taskboard.onrender.com/login) →「ゲストで試す」を選ぶと、登録なしで24時間使えます。サンプルのタスクにタグを付け、タグで絞り込んでみてください。休止後の初回表示には時間がかかることがあります。

![サンプルのタスクが入った Taskboard の画面](docs/taskboard.png)

認証・データの分離・期限切れ処理を Rust で実装しています。[仕様](SPEC.md)と[設計](DESIGN.md)に判断理由を、[HTTP テスト](tests/social.rs)に外部アカウントの付け替えを拒否する例をまとめています。

## できること

- メールアドレスとパスワードで自分専用のボードを使う。登録せずに試すときはログイン画面からゲストとして開始する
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
cargo run -- serve --host 127.0.0.1 --port 8000
```

[http://127.0.0.1:8000](http://127.0.0.1:8000) を開きます。登録すると空のボードが開きます。ゲストで開始するたびに専用のサンプルが入り、24時間で利用期限を迎えます。ゲストのボードにはログアウト後に再ログインできません。

## 認証導入前のタスクを引き継ぐ

既存環境ではサーバーを止め、SQLite ファイルをバックアップしてから `cargo run -- migrate` を実行します。移行前のタスクとタグは所有者未設定で保管されます。本人のアカウントを登録し、管理者がプロジェクトのフォルダで次のコマンドを実行します。メールアドレスは登録したものに置き換えてください。

```bash
cargo run -- taskboard:claim your-address@example.com
```

所有者未設定の全タスクとタグが、関連を保ったまま指定先に移ります。引き継ぎ先に同名のタグがあると中止するため、登録直後の空のボードでの実行を推奨します。完了後にボードを再読み込みしてください。

## 開発モードで起動する

環境設定とマイグレーションを済ませたら、Node.js 24.11 以上の 24 系を有効にして実行します。

```bash
node -v
laravel --version
laravel dev
```

Laravel CLI が `package.json` の開発スクリプトを実行し、Rust サーバー、Vite とスケジューラを起動します。[http://localhost:8000](http://localhost:8000) を開きます。`npm run dev` でも同じ開発スクリプトを実行できます。

### ゲストの自動削除

`serve` 単体で動かすときは別のターミナルで `cargo run -- schedule:work` を起動します。常設環境ではアプリのディレクトリで `taskboard schedule:run` を毎分実行します。期限を過ぎたゲストと関連データは次回の定期処理で削除されます。

[仕様](SPEC.md) · [設計と検証](DESIGN.md)

## 実装のポイント

- **Laravel Rust + SQLite**。Rust の列挙型で状態と優先度を表現し、期限はカレンダーの日付型で保存します。入力検証を通過したフィールドをモデルに反映します。 [ハンドラー](src/http/handlers/tasks.rs) · [データモデル](src/models/task.rs)
- **Inertia + React + TypeScript**。Rust のルートがタスク一覧を React のページに渡します。フォームは Inertia で送信し、検索と絞り込みは取得した一覧から即時に反映します。 [ボード画面](resources/js/pages/Tasks/Index.tsx)
- **部分更新**。カードから状態を変更すると、状態だけを `PATCH` します。編集画面から期限を空にすると、保存済みの期限を解除できます。 [HTTP テスト](tests/tasks.rs)

## テスト

フロントは `npm run lint` で整形と静的解析をまとめて検査します。自動修正は `npm run lint:fix` で実行できます。既存の `check` と `check:fix` も同じ設定を使います。

```bash
cargo test
cargo fmt --check
npm run lint
npm run types:check
npm run build
```

## Render Free と Neon Free で公開する

**すでに公開済みの場合**は[本番の更新手順](docs/deployment.md)を参照してください。自動デプロイはオフです。以下は新しい環境を作るときの手順です。

1. Neon に公開専用の PostgreSQL を作り、直接接続用の URI の SSL 設定を `sslmode=verify-full` にします。接続先と証明書を検証します。
2. Render で [render.yaml](render.yaml) を使い、Web Service が Free であることとワークスペースの課金設定を確認します。公開用の `APP_KEY` は信頼できる端末で `cargo run -- key:generate --show` を使って新規生成し、`DATABASE_URL` とともに Render の環境変数に設定します。値は非公開で保管し、再デプロイ時も同じ鍵を使います。
3. 起動時にマイグレーションを適用し、HTTP サーバーとスケジューラを実行します。公開 URL は Render の `RENDER_EXTERNAL_URL` から取得します。独自ドメインの場合は `APP_URL` で指定します。
4. 公開 URL を使い、下記の OAuth 設定を本番専用に作成します。Render で各社の ID とシークレットを設定して再デプロイします。
5. `/up` と `/login`、ゲスト利用、各ログイン方法、再起動後のタスクとタグ保持を確認します。更新時は Render の手動デプロイを使います。

無料枠では休止後の初回表示に時間がかかります。ゲストは24時間で利用できなくなり、休止中に期限が来たデータは再開後の定期処理で削除されます。ワークスペース内の無料稼働時間、転送量、ビルド時間と DB の利用量を確認してください。[Render の無料枠](https://render.com/docs/free)・[Neon のプラン](https://neon.com/docs/introduction/plans)

## ライセンス

Laravel Rust スターターの [MIT ライセンス](LICENSE.md) を同梱しています。

## アカウント設定

- Google・GitHub の両方を連携すると、片方を選んで解除できます。パスワードがある場合も、最後の連携は残ります。連携解除でタスクやタグは消えません。
- 「アカウントを削除」では、登録時のパスワードまたは連携済みサービスで本人確認し、「削除」と入力して確定します。外部認証後の確認は5分間有効です。
- 削除すると、その人のボード、タグ、連携、全端末のログインセッションが消え、アプリから復元できません。Google・GitHub のアカウントや各サービス側の許可は残ります。

## Google・GitHub ログイン（任意）

既存環境では SQLite をバックアップしてから `cargo run -- migrate` を実行します。両方とも未設定ならメール認証とゲストだけが表示されます。

1. [Google Cloud](https://console.cloud.google.com/apis/credentials) でウェブアプリ用の OAuth クライアント、または [GitHub Developer Settings](https://github.com/settings/developers) で OAuth App を作成します。開発用と公開用は分けます。
2. `APP_URL=http://localhost:8000` で開発する場合、Google に `http://localhost:8000/auth/google/callback`、GitHub に `http://localhost:8000/auth/github/callback` を登録します。ブラウザでも同じホストを使います。
3. 有効にするサービスの `GOOGLE_CLIENT_ID` と `GOOGLE_CLIENT_SECRET`、または `GITHUB_CLIENT_ID` と `GITHUB_CLIENT_SECRET` をサーバーの環境変数か Git 管理外のローカル `.env` に設定して再起動します。値はチャットや `.env.example` に貼らず、`VITE_` 接頭辞も付けません。
4. ログイン画面で「Googleで続ける」または「GitHubで続ける」を選び、同意後に空のボードが開くこと、ログアウトして再度同じボードに戻れることを確認します。既存ユーザーは先に通常の方法でログインし、ボードの「アカウント設定」から「Googleと連携」または「GitHubと連携」を選びます。同じ確認済みメールを使用してください。ゲストは連携できません。

公開時は HTTPS の公開URLに合わせて `APP_URL` と各コールバックを設定し、`APP_DEBUG=false`、`SESSION_SECURE_COOKIE=true`、`SESSION_SAME_SITE=lax`、`SESSION_ENCRYPT=true` を使用します。プロキシや監視サービスを含め、コールバックのクエリ文字列、Cookie、認証ヘッダーをログに残さないよう設定してください。秘密情報が漏れた場合は提供元で失効・再発行してください。
