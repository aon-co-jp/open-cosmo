> **📌 2026-11-05: REST は全廃した。** 本書の `/api/...` の記述は旧 REST のもの(歴史的記録)。現在の管理 API は `POST /open_runo.admin.v1.Admin/<Method>`(gRPC / gRPC-web / Connect、定義は `crates/open-runo-proto/proto/open_runo/admin/v1/admin.proto`)。対応: `/api/schemas`→`RegisterSchema`、`/api/db/...`→`DbGet`/`DbPut` など、`/api/feature-flags`→`*FeatureFlag*`。詳細は `CLAUDE.md` 冒頭の「REST 全廃」節。

# Database Coordination Layer — DUAL DATABASE

Implemented in [`crates/open-runo-db`](../crates/open-runo-db).

---

## aruaru-db + MongoDB

MongoDB handles OLTP. aruaru-db stores version history via pgwire. Only tables routed to Both receive two writes. Writes are not atomic across stores.
通常の処理には MongoDB、履歴には pgwire 経由で aruaru-db を使います。Both のテーブルのみ両方に書き込みます。片方だけ成功する場合があります。

## ルーティング戦略

`DualBackend` が論理テーブル名に基づいてバックエンドを選択します。

```
書き込み要求
    │
    ▼
DualBackend::put(table, key, value)
    │
    ├── table == "sessions" / "api_keys" / "rate_limits"
    │       → MongoDB のみ（OLTP 最優先）
    │
    ├── table == "schemas" / "backup_jobs"
    │       → MongoDB ＋ aruaru-db 両方（耐久性）
    │
    └── table == "schema_history" / "change_records" / "audit_log"
            → aruaru-db のみ（Git-on-SQL で自動バージョン管理）
```

### テーブル→ターゲット対応表

| 論理テーブル | ターゲット | 理由 |
|---|---|---|
| `sessions` | MongoDB | 高頻度 OLTP・Git 管理不要 |
| `api_keys` | MongoDB | セキュリティ系・参照が多い |
| `rate_limits` | MongoDB | 超高頻度・低レイテンシ必須 |
| `schemas` | **両方** | 現行スキーマ + バージョン履歴の両方が必要 |
| `backup_jobs` | **両方** | 耐久性を最大化 |
| `schema_history` | aruaru-db | 全変更を Git コミット形式で保存 |
| `change_records` | aruaru-db | 承認フロー・ロールバック対象 |
| `audit_log` | aruaru-db | 不変監査証跡・時系列クエリ |

---

## クレート構造

```
crates/open-runo-db/src/
├── lib.rs           ← DbBackend trait / InMemoryBackend / PostgresBackend / AruaruDbBackend
├── dual.rs          ← DualBackend / DatabaseTarget / RoutingTable
└── migration.rs     ← CREATE TABLE kv_store (idempotent DDL)
```

### Feature flags

```toml
# Cargo.toml of the consuming crate
open-runo-db = { workspace = true, features = ["dual"] }
# dual = aruaru + mongodb
```

---

## 起動フロー

```rust
let db = DualBackend::connect(&aruaru_url, &mongo_uri, &database).await?;
let state = AppState::with_db(Arc::new(db));
```

---

## aruaru-db について

aruaru-db は open-cosmo と同じ `open-aruaru` プロジェクト内で開発している
Pure Rust 製の分散データベースです。

主な特徴：

- **Git-on-SQL** — Prolly Tree でデータをバージョン管理。`git commit / branch / merge` 相当の操作が SQL でできる
- **PostgreSQL wire 互換** — psql / DBeaver / sqlx がそのまま接続できる（ポート 5433）
- **列指向分析** — Apache Arrow + DataFusion による高速 OLAP クエリ
- **Raft 分散合意** — `openraft` による強整合クラスタ
- **Versionless GraphQL** — `async-graphql` によるスキーマ進化対応 GraphQL API

詳細は [`../../aruaru-db/ARCHITECTURE.md`](../../aruaru-db/ARCHITECTURE.md) を参照してください。

---

## 今後の拡張予定

- `DualBackend::list_with_history(table, key)` — aruaru-db のコミット履歴を取得する API
- 時系列クエリ: `AS OF COMMIT '<hash>'` のラッパー
- `DualBackend` への `open-runo-router` エンドポイント追加（`/api/db/history`, `/api/db/branches`）
