# Taskboard の本番更新手順

[公開サイト](https://mocha-taskboard.onrender.com/login) · [GitHub の main](https://github.com/mocha-06/taskboard/tree/main) · [Render Dashboard](https://dashboard.render.com/)

Render の既存 Web Service **mocha-taskboard**（Docker、Free、Singapore）を更新する。自動デプロイはオフ。GitHub に push しただけでは本番に反映されない。通常の更新ではサービスや Neon の DB を作り直さない。初回構築は [README](../README.md#render-free-と-neon-free-で公開する) を参照。

## 1. 変更を検証して main に反映する

リポジトリ直下で実行する。ブランチが `main` で、意図した変更だけがあることを確認する。DB 変更があるときは、旧版でも移行後の DB を使えるか、復旧手段があるかを先に確認する。

```sh
git status -sb
git diff --check
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
npm ci
npm run lint
npm run types:check
npm run build
```

すべて成功したら対象ファイルを選んで `git add` し、`git diff --cached` で秘密情報やローカル DB が含まれないことを確認してコミットする。コミット済みなら次から進める。

```sh
git push origin main
git rev-parse HEAD
git ls-remote origin refs/heads/main
```

最後の2つのコマンドで表示されたコミット ID が一致することを確認し、控えておく。公開するのは `main` だけにする。

## 2. Render で手動デプロイする

1. Dashboard で **mocha-taskboard** を開く。リポジトリが `mocha-06/taskboard`、ブランチが `main` であることを確認する。
2. **Manual Deploy → Deploy latest commit** を選ぶ。公開対象を固定したい場合は **Deploy a specific commit** で手順1の ID を指定する。[Render の手動デプロイ](https://render.com/docs/deploys#manual-deploys)
3. デプロイ詳細でコミット ID を照合し、ビルドと起動のログを確認する。[起動スクリプト](../docker/entrypoint.sh) が `migrate --force` を実行し、続いて HTTP サーバーとスケジューラを起動する。通常は手動での追加移行は不要。
4. **Live** になったら、次の手順で公開サイトを確認する。

### 環境変数だけを変更する場合

**Environment** で変更対象だけを編集する。OAuth の ID・シークレットなど実行時設定のみなら **Save and deploy** を選ぶ。保存だけで済ませた場合は次のデプロイまで反映されない。[Render の環境変数設定](https://render.com/docs/configure-environment-variables)

- 既存の `APP_KEY` は維持する。`DATABASE_URL` は本番用 Neon の直接接続 URI で `sslmode=verify-full` を使う。設定項目は [render.yaml](../render.yaml) を参照する。秘密値は Git・チャット・スクリーンショットに残さない。
- Google と GitHub はそれぞれ `GOOGLE_CLIENT_ID`・`GOOGLE_CLIENT_SECRET`、`GITHUB_CLIENT_ID`・`GITHUB_CLIENT_SECRET` を設定する。サービス側に登録する戻り先は以下のとおり。アプリ側は起動時に公開 URL から生成する。

| サービス | 本番のリダイレクト URI |
| --- | --- |
| Google | `https://mocha-taskboard.onrender.com/auth/google/callback` |
| GitHub | `https://mocha-taskboard.onrender.com/auth/github/callback` |

## 3. 公開された内容を確認する

次のコマンドは Cookie を送らず、HTTP ステータスと配信中のログイン画面の JS ファイル名だけを表示する。

```sh
base=https://mocha-taskboard.onrender.com
curl -fsS -o /dev/null -w 'up %{http_code}\n' "$base/up"
curl -fsS -o /dev/null -w 'login %{http_code}\n' "$base/login"
curl -fsS "$base/login" | grep -Eo 'Login-[A-Za-z0-9_-]+\.js' | sort -u
```

- `up 200` と `login 200` を確認する。無料プランの休止後は初回応答に時間がかかる。
- 画面を変更した場合、Render の今回のビルドログにある `public/build/assets/Login-….js` と上の出力を照合する。ボードだけを変更した場合は、ブラウザの開発者ツールの Network で `Index-….js` も照合する。変更がないファイルの名前は変わらないことがある。
- ブラウザで「ゲストで試す」からタスク作成、タグ付け、絞り込み、再読み込み、ログアウトを確認する。認証を変更した場合はテスト用アカウントで再ログインし、同じボードが開くことも確認する。連携は「アカウント設定」から行う。

## 4. 旧版が表示される・起動に失敗する場合

| 状況 | 対応 |
| --- | --- |
| 手順3は新版でブラウザだけ旧版 | 強制再読み込み（Mac は ⌘ + Shift + R）かプライベートウィンドウで確認する。 |
| Live でも Cookie なしの応答が旧版 | コミット ID とビルドログを照合し、切り替えを待って再確認する。旧版のままなら **Deploy a specific commit** で同じ ID を再デプロイし、手順3を繰り返す。 |
| ビルド成果物が古い | 対象ファイルが Git と Docker のビルド対象に含まれるか調べる。必要なら `main` の先頭を再確認して **Clear build cache & deploy** を使う。 |
| ビルドや起動が失敗 | ログの最初のエラーを確認する。ビルド、環境変数、Neon 接続、マイグレーション、ポートと `/up` の順に切り分ける。本番 DB の初期化は行わない。 |

障害時に旧版へ戻す場合は、現在の DB と互換性がある直近の正常なデプロイで **Rollback → Rollback to this deploy** を選び、手順3を再実行する。アプリを戻しても Neon のデータや適用済みのマイグレーションは戻らない。[Render のロールバック](https://render.com/docs/rollbacks)
