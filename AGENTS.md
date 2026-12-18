# open-cosmo — Codex / ChatGPT

## open-cosmo — proposal review / 設計案の確認

Keep APQ registration separate from the trusted list. Verify generated clients against the deployed router.

APQ 登録と許可リストを分離し、実際に配備するルーターで生成クライアントを検証します。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 Maintain existing README translations together. / 既存の各言語版 README を同期します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm)

## Open choice / 未決の選択肢

Compare a single approach with a hybrid and selective reuse. Explain the added maintenance cost for solo and team projects. Keep the following trial provisional. / 単独採用、併用、長所だけを取り入れる案を比較し、個人・チーム別に保守負担を示します。以下は未決の試行案です。

Keep one graph. Generate clients where integration tests show equivalent authorization, errors and payloads.

単一グラフを維持し、認可、エラー、応答内容の同等性を連携試験で確認できる用途でクライアント生成を検討します。

## VersionLessAPI / 互換性

Before changing public types, schemas, routes or RPC methods, check POLICY.md and PORTING.md. Add optional contracts first, keep existing clients working, and record deprecation and usage checks. Do not add REST or a versioned URL. Existing versioned names remain compatibility surface until a safe, measured migration is complete.

公開型、スキーマ、経路、RPC メソッドを変更する前に POLICY.md と PORTING.md を確認します。先に任意の契約を追加し、既存クライアントを維持し、非推奨化と利用状況の確認を記録します。REST と版付き URL は追加しません。既存の版付き名称は安全性と利用状況を確認した段階移行が完了するまで互換面として保ちます。
