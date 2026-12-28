このリポジトリで作業するエージェントは以下のルールに従うこと。

## 開発ルール

- `DEV_LOG` ディレクトリを作成し、作業ログを `YYYYMMDD.md` 形式で記録する（例: `DEV_LOG/20261124.md`）。
- 作業の切りのよいところで自動的に `git commit` および `git push` を行う（ユーザーへの確認不要）。
- 認証情報・API キー・OAuth トークン（`~/.openrouter_env`, `~/.rclone_oauth_env`, `~/.config/rclone/rclone.conf` 等）はリポジトリ外に `chmod 600` で隔離し、GitHub へ絶対にコミットしない。
