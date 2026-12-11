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

    cargo install sqlx-cli --version 0.8.6 --no-default-features --features postgres,rustls --locked
    DATABASE_URL=postgres://localhost/shinonome_development cargo sqlx prepare --workspace

(`sqlx-cli` の版は、Cargo.lock の sqlx に合わせる。) 作り直さないと、オフラインのビルドは
`no cached data for this query` で失敗する。

`cargo sqlx prepare --workspace --check` は、`.sqlx/` が古いと失敗する。CI で動かすには、
shinonome のスキーマを入れた Postgres が要る (まだ CI にはない)。

## 移行の状況

`export/work_indexes.rs` だけがこの形。ほかは、`sqlx::query_as` に文字列で渡している。
