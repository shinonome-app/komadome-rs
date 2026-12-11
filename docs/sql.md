# SQL (export)

`komadome export` が DB から読む SQL は、`crates/komadome/queries/export/*.sql` に置く。
`sqlx::query_file_as!` で読むので、カラム名の誤り、型の不一致、構造体とのずれは、**コンパイル時**に分かる。
SQL は、プレースホルダ (`$1` ...) だけで書く。`format!` で SQL を組み立てない（マクロは文字列リテラルしか受けない）。

## NULL の印

sqlx は、式 (`COALESCE`、`CONCAT` など) の結果を NULL かもしれないと見なす。NULL にならないものは、
列名の別名の末尾に `!` を付ける (`AS "title!"`)。NULL になりうるのに Rust 側が `String` のままだと、コンパイルが通らない。

## ビルドと `.sqlx/`

マクロは、検査のために、ビルド時に DB を見るか、`.sqlx/` に保存したメタデータを読む。
CI と Docker は DB を持たないので、`SQLX_OFFLINE=true` で `.sqlx/` を読む。

SQL かスキーマを変えたら、メタデータを作り直してコミットする:

    cargo install sqlx-cli --version 0.9.1 --no-default-features --features postgres,rustls
    DATABASE_URL=postgres://localhost/shinonome_development cargo sqlx prepare --workspace

(`sqlx-cli` の版は、Cargo.lock の sqlx に合わせる。0.9 の sqlx-cli は `--locked` で入れられない。) 作り直さないと、オフラインのビルドは
`no cached data for this query` で失敗する。

`cargo sqlx prepare --workspace --check` は、`.sqlx/` が古いと失敗する。CI (ci.yml の sqlx ジョブ) は、
db/schema.sql を入れた Postgres 17 に対して実行する。

## 移行の状況

`export/work_indexes.rs` だけがこの形。ほかは、`sqlx::query_as` に文字列で渡している。

## スキーマ (`db/schema.sql`)

komadome-rs は shinonome の DB を直接読む。スキーマの持ち主は shinonome (`db/schema.rb`) で、
`db/schema.sql` はその写しである。`scripts/dump-schema.sh <shinonome のチェックアウト>` が、
使い捨ての DB に schema.rb を読み込み、`pg_dump` (17) で取り出して作る。手では編集しない。

- ci.yml の sqlx ジョブは、`db/schema.sql` を Postgres に入れ、`.sqlx/` が古くないかを見る。
- schema-drift.yml は、毎日、shinonome の最新からスキーマを作り直し、`db/schema.sql` と比べる。
  shinonome のスキーマが変わると失敗する。

更新の手順 (shinonome のスキーマが変わったとき):

    scripts/dump-schema.sh ../shinonome                # db/schema.sql を作り直す
    createdb komadome_check && psql -d komadome_check -f db/schema.sql
    DATABASE_URL=postgres://localhost/komadome_check cargo sqlx prepare --workspace
    dropdb komadome_check

`.sqlx/` は、開発用の DB ではなく、db/schema.sql を入れた DB から作る (開発用の DB は、
shinonome の未公開の変更を含むことがあり、CI と食い違う)。
