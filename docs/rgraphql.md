# RGraphQL

登録済み操作には [RGraphQL](https://github.com/aon-co-jp/RGraphQL/tree/adb9d1f90624d50f79273bf8ff35fb996fad2392) を同梱しています。登録と APQ の保存時に構文と一部の構造を検査します。登録済みハッシュ、既存データ、実行時の認可、スキーマ検証、実行エンジンは変更しません。新規登録には [上限](https://github.com/aon-co-jp/RGraphQL/blob/adb9d1f90624d50f79273bf8ff35fb996fad2392/docs/RGraphQL.md) が適用されます。

The bundled RGraphQL checks syntax and selected structural rules at registration, including APQ writes. Hash lookup, stored records, authorization, schema validation and execution are unchanged. New registrations are subject to the linked limits.

```sh
cargo test --locked -p rgraphql --all-features
cargo test --locked -p open-runo-persisted-queries
```
