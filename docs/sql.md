# SQL (export)

`komadome export` が DB から読む SQL は、`crates/komadome/queries/export/*.sql` に置く。
`sqlx::query_file_as!` で読むので、カラム名の誤り、型の不一致、構造体とのずれは、**コンパイル時**に分かる。
SQL は、プレースホルダ (`$1` ...) だけで書く。`format!` で SQL を組み立てない（マクロは文字列リテラルしか受けない）。

## NULL の印

sqlx は、カラムが NULL になるかを、DB に問い合わせて**推定**する。この推定は当てにならない。
式 (`COALESCE`、`CONCAT`、`COUNT`) の結果は NULL かもしれないと見なされるうえ、`LEFT JOIN LATERAL` や
外部結合から来る列を、NULL にならないと**誤って**推定することがある。その列が実際に NULL を返すと、
実行時に `unexpected null; try decoding as an Option` で落ちる (開発データに、その行がなければ気付けない)。

そこで、推定に頼らず、列名の別名で明示する:

- `AS "title!"` : NULL にならない。Rust 側が `String` などの列。
- `AS "title_kana?"` : NULL になりうる。Rust 側が `Option` の列は、**すべて** `?` を付ける。

外部結合 (`LEFT JOIN`、`LEFT JOIN LATERAL`) から来る列は、とくに `?` を付け忘れないこと。
## ビルドと `.sqlx/`

マクロは、検査のために、ビルド時に DB を見るか、`.sqlx/` に保存したメタデータを読む。
CI と Docker は DB を持たないので、`SQLX_OFFLINE=true` で `.sqlx/` を読む。

SQL かスキーマを変えたら、メタデータを作り直してコミットする:

    cargo install sqlx-cli --version 0.9.1 --no-default-features --features postgres,rustls
    make sqlx-prepare

(`sqlx-cli` の版は、Cargo.lock の sqlx に合わせる。0.9 の sqlx-cli は `--locked` で入れられない。) 作り直さないと、オフラインのビルドは
`no cached data for this query` で失敗する。

`make sqlx-prepare` は、一時の DB を作り、db/schema.sql だけを入れて、`cargo sqlx prepare --workspace` を実行し、
DB を消す。サーバーは `SQLX_PG` (既定は `postgres://localhost`) で変えられる。

`make sqlx-check` (`cargo sqlx prepare --workspace --check`) は、`.sqlx/` が古いと失敗する。CI (ci.yml の sqlx ジョブ) は、
db/schema.sql を入れた Postgres 17 に対して、同じ検査を実行する。

**開発用の DB (`shinonome_development`) に対して作り直さないこと。** スキーマが同じでも、sqlx は外部結合や式の列の NULL を、
実行計画から推定する (上の「NULL の印」)。計画はデータの量で変わるので、データの入った DB では、空の DB と違う推定が
`.sqlx/` に書かれる。`?` と `!` の印があるので Rust の型は変わらないが、ファイルの中身が CI の作るものと食い違い、
CI の検査が落ちる。

## テスト (本物の Postgres で export を試す)

`commands/export/mod.rs` と `commands/generate_zip/mod.rs` のテストは、`#[sqlx::test]` で、テストごとに新しい
DB を作り、`db/schema.sql` と `crates/komadome/tests/db/data.sql` を入れて、すべての export と zip を実行する。
出力の各ファイルを `tests/golden/export/`、`tests/golden/zip/` の保存したものと比べ、NULL の経路 (著者のいない作品など) は、別に直接確かめる。

    DATABASE_URL=postgres://localhost/postgres cargo test export_      # DATABASE_URL は、DB を作れるサーバーを指す
    UPDATE_GOLDEN=1 DATABASE_URL=postgres://localhost/postgres cargo test export_   # 意図した変更のあと。差分を読む

`DATABASE_URL` がないと、これらのテストは失敗する (CI は Postgres を用意している)。
データは、少ない行で SQL の分かれ目を通すように書いてある (先頭のコメントを参照)。
SQL を変えたら、まず `?` と `!` の印と、このテストの出力の差を見る。

## 書き方

- 短いクエリ (数行まで) は、`sqlx::query_as!(Row, "SELECT ...")` のように、Rust の中に直接書く。
- 長いものは、`queries/` の `.sql` ファイルにして、`sqlx::query_file_as!` で読む。ファイルの先頭に、
  `$n` の意味と、規則 (公開済み、作業中) を、コメントで書く。
- 値を 1 つ返すものは `query_scalar!` / `query_file_scalar!`、型を名づけない行は `query!` / `query_file!`。
- 年の比較 (`extract(year FROM ...)`) は、結果が NUMERIC なので `::int` を付ける。付けないと、
  パラメータが NUMERIC と推定されて、コンパイルが通らない。
- `ORDER BY` は、行が一意に決まるように、最後に主キーなどを足す (同順位の行が、実行のたびに入れ替わり、
  出力が変わるのを防ぐ。`rsync` が、変わっていないファイルまで送ってしまう)。
- 列が `Option` でも、外部結合も式も通さず、テーブルの列をそのまま選ぶだけなら、`?` は要らない
  (sqlx は、テーブルの NOT NULL から、正しく推定できる)。それ以外は、上のとおり、明示する。

## 「著者」の定義 (図書カードの URL)

図書カードの URL は `/cards/<最初の著者>/card<作品>.html` で、「最初の著者」は、
`work_people` の `role_id = 1` のうち `id` が最小の人物。この定義は、次の SQL に同じ形で書いてある。
変えるときは、すべてを一緒に変える。

- `export/works_without_author.sql` (著者のいない公開作品で export を止める検査)
- `export/work_indexes.sql` (`LEFT JOIN LATERAL`)
- `export/person_works.sql`
- `export/top_authors.sql`
- `export/whatsnew_card_people.sql`

検査だけが先に変わると、検査は通るのにビルドで落ちる。`export/mod.rs` のテスト
`the_author_check_agrees_with_the_pages_data` が、検査と `work_indexes` の食い違いを検出する。

## 移行の状況

`export` と `generate_zip` の SQL は、すべて、コンパイル時に検査される形になった (`sqlx::query_as` などに、
実行時の文字列を渡している所は、残っていない)。

「公開済み」「作業中」の規則 (`work_status_id` の述語) は、各 SQL に直接書いてある。
`export/db_helpers.rs` のテストが、決まった形 (作品の表の別名 `w` を含む) のどれかであることを確かめる。
